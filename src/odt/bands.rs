use super::*;
use std::sync::Arc;

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Band {
    metrics: Vec<(&'static str, String)>,
    color: Option<u32>,
    image: Option<Arc<[u8]>>,
    repeat: String,
    shapes: Vec<geometry::Shape>,
}

pub(super) fn read(
    shared: &Document,
    layout: Node,
    master: Node,
    styles: &Styles,
    name: &str,
    z: &mut Archive,
    budget: &mut usize,
) -> Result<Option<Band>> {
    let Some(content) = master.children().find(|v| v.has_tag_name(name)) else {
        return Ok(None);
    };
    let tag = format!("{name}-style");
    let Some(p) = layout
        .children()
        .find(|v| v.has_tag_name(tag.as_str()))
        .and_then(|v| {
            v.children()
                .find(|x| x.has_tag_name("header-footer-properties"))
        })
    else {
        return Ok(None);
    };
    let mut band = Band::default();
    for key in [
        "min-height",
        "height",
        "margin-left",
        "margin-right",
        "margin-top",
        "margin-bottom",
        "padding",
        "padding-left",
        "padding-right",
        "padding-top",
        "padding-bottom",
    ] {
        if length(attr(p, key)).is_some() {
            band.metrics.push((key, attr(p, key).into()));
        }
    }
    let color = attr(p, "background-color")
        .strip_prefix('#')
        .or_else(|| attr(p, "fill-color").strip_prefix('#'));
    band.color = color
        .filter(|s| s.len() == 6)
        .and_then(|s| u32::from_str_radix(s, 16).ok());
    let image = p
        .children()
        .find(|v| v.has_tag_name("background-image") && !attr(*v, "href").is_empty())
        .or_else(|| {
            let id = attr(p, "fill-image-name");
            if attr(p, "fill") != "bitmap" || id.is_empty() {
                return None;
            }
            shared
                .descendants()
                .find(|v| v.has_tag_name("fill-image") && attr(*v, "name") == id)
        });
    if let Some(img) = image {
        let path = attr(img, "href").trim_start_matches("./");
        if path.starts_with("Pictures/") && !path.contains("..") && z.index_for_name(path).is_some()
        {
            let size = z.by_name(path).map_err(err)?.size() as usize;
            *budget = budget
                .checked_sub(size)
                .ok_or("ODT · header/footer image")?;
            let data = part(z, path)?;
            if data.starts_with(b"\x89PNG\r\n\x1a\n") || data.starts_with(&[255, 216, 255]) {
                band.image = Some(data.into());
                band.repeat = match [attr(img, "repeat"), attr(p, "repeat")]
                    .into_iter()
                    .find(|s| !s.is_empty())
                {
                    Some("stretch") => "stretch",
                    Some("no-repeat") => "no-repeat",
                    _ => "repeat",
                }
                .into();
            }
        }
    }
    for shape in content
        .descendants()
        .filter(|x| matches!(x.tag_name().name(), "custom-shape" | "rect" | "ellipse"))
    {
        if let Some(item) = geometry::read(shape, styles, &Paper::default(), "") {
            band.shapes.push(item);
        }
    }
    Ok((band.color.is_some() || band.image.is_some() || !band.shapes.is_empty()).then_some(band))
}
impl Band {
    pub(super) fn write<'a>(
        &'a self,
        id: usize,
        name: &str,
        paper: &Paper,
        styles: &mut String,
        pics: &mut Vec<(String, &'a [u8])>,
    ) -> (String, String) {
        let mut props = String::new();
        for (key, value) in &self.metrics {
            let prefix = if *key == "height" { "svg" } else { "fo" };
            props += &format!(r#" {prefix}:{key}="{}""#, esc(value));
        }
        if let Some(rgb) = self.color {
            props += &format!(r##" fo:background-color="#{rgb:06x}""##);
        }
        let mut image = String::new();
        if let Some(data) = &self.image {
            let ext = if data.starts_with(&[255, 216]) {
                "jpg"
            } else {
                "png"
            };
            let file = format!("Pictures/{name}{id}.{ext}");
            image = format!(
                r#"<style:background-image xlink:href="{file}" xlink:type="simple" xlink:actuate="onLoad" style:repeat="{}"/>"#,
                self.repeat
            );
            pics.push((file, data));
        }
        let mut body = String::new();
        let mut shapes = self.shapes.clone();
        geometry::Shape::separate(&mut shapes, paper);
        for (j, s) in shapes.iter().enumerate() {
            geometry::write(s, paper, &format!("Band{name}{id}_{j}"), &mut body, styles);
        }
        (
            format!(
                r#"<style:{name}-style><style:header-footer-properties{props}>{image}</style:header-footer-properties></style:{name}-style>"#
            ),
            body,
        )
    }
}

#[test]
fn distinct_band_paints_survive_two_saves() {
    let mut d = Doc::default();
    let mut bg = masters::Background::default();
    bg.bands = [
        Some(Band {
            color: Some(0x104387),
            metrics: vec![("margin-bottom", "0.5cm".into())],
            ..Default::default()
        }),
        Some(Band {
            repeat: "stretch".into(),
            image: Some(Arc::from(&b"\x89PNG\r\n\x1a\n"[..])),
            ..Default::default()
        }),
    ];
    d.odt_backgrounds = vec![bg];
    let copy = exchange(&exchange(&d, "band-paints"), "band-paints-again");
    assert_eq!(copy.odt_backgrounds, d.odt_backgrounds);
}
