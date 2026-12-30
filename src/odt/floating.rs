use super::*;
use std::sync::Arc;

// Preserve paragraph-anchored picture boxes without importing XML or resolving links.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Picture {
    data: Arc<[u8]>,
    kind: &'static str,
    width: f64,
    height: f64,
    x: f64,
    y: f64,
    centered: bool,
    inner: [f64; 4],
    opacity: u8,
}

fn graphic<'a>(styles: &Styles<'a>, frame: Node, key: &str) -> &'a str {
    styles
        .get(attr(frame, "style-name"))
        .and_then(|s| s.children().find(|n| n.has_tag_name("graphic-properties")))
        .map_or("", |p| attr(p, key))
}

pub(super) fn read(
    n: Node,
    z: &mut Archive,
    styles: &Styles,
    budget: &mut usize,
) -> Result<Vec<Picture>> {
    let mut result = vec![];
    for frame in n
        .children()
        .filter(|x| x.has_tag_name("frame") && attr(*x, "anchor-type") == "paragraph")
    {
        let Some(container) = frame.children().find(|x| x.has_tag_name("text-box")) else {
            continue;
        };
        let Some(pic) = container.descendants().find(|x| x.has_tag_name("frame")) else {
            continue;
        };
        let Some(img) = pic.children().find(|x| x.has_tag_name("image")) else {
            continue;
        };
        let path = attr(img, "href")
            .strip_prefix("./")
            .unwrap_or(attr(img, "href"));
        if !path.starts_with("Pictures/") || path.contains("..") || z.index_for_name(path).is_none()
        {
            continue;
        }
        let size = z.by_name(path).map_err(err)?.size() as usize;
        *budget = budget.checked_sub(size).ok_or("ODT · floating images")?;
        let data = part(z, path)?;
        let kind = if data.starts_with(b"\x89PNG\r\n\x1a\n") {
            "png"
        } else if data.starts_with(&[0xd7, 0xcd, 0xc6, 0x9a]) {
            "wmf"
        } else if data.starts_with(&[0xff, 0xd8, 0xff]) {
            "jpg"
        } else {
            continue;
        };
        let val = |node, key| length(attr(node, key)).unwrap_or_default();
        let (w, h) = (val(pic, "width"), val(pic, "height"));
        if w <= 0. || h <= 0. {
            continue;
        }
        let opacity = graphic(styles, pic, "image-opacity")
            .strip_suffix('%')
            .and_then(|s| s.parse::<u8>().ok())
            .unwrap_or(100)
            .min(100);
        result.push(Picture {
            data: data.into(),
            kind,
            width: val(frame, "width").max(0.1),
            height: val(container, "min-height").max(0.1),
            x: val(frame, "x"),
            y: val(frame, "y"),
            centered: graphic(styles, frame, "horizontal-pos") == "center",
            inner: [val(pic, "x"), val(pic, "y"), w, h],
            opacity,
        });
    }
    Ok(result)
}

pub(super) fn write<'a>(
    p: &'a Picture,
    body: &mut String,
    styles: &mut String,
    pics: &mut Vec<(String, &'a [u8])>,
) {
    let id = pics.len();
    let file = format!("Pictures/float{id}.{}", p.kind);
    let mut style = |key: &str, center: bool, opacity: u8| {
        let parent = if key == "Box" { "Frame" } else { "Graphics" };
        let pos = if center { "center" } else { "from-left" };
        *styles += &format!(
            r#"<style:style style:name="{key}{id}" style:parent-style-name="{parent}" style:family="graphic"><style:graphic-properties style:vertical-pos="from-top" style:vertical-rel="paragraph" style:horizontal-pos="{pos}" style:horizontal-rel="paragraph" fo:padding="0pt" fo:border="none" draw:image-opacity="{opacity}%"/></style:style>"#
        );
    };
    let (x, y, w, h) = (p.x, p.y, p.width, p.height);

    style("Box", p.centered, 100);
    *body += &format!(
        r#"<draw:frame draw:style-name="Box{id}" text:anchor-type="paragraph" svg:x="{x}pt" svg:y="{y}pt" svg:width="{w}pt"><draw:text-box fo:min-height="{h}pt"><text:p>"#
    );
    let [x, y, w, h] = p.inner;
    style("Pic", false, p.opacity);
    *body += &format!(
        r#"<draw:frame draw:style-name="Pic{id}" text:anchor-type="paragraph" svg:x="{x}pt" svg:y="{y}pt" svg:width="{w}pt" svg:height="{h}pt"><draw:image xlink:href="{file}" xlink:type="simple" xlink:show="embed" xlink:actuate="onLoad"/></draw:frame>"#
    );

    *body += "</text:p></draw:text-box></draw:frame>";
    pics.push((file, &p.data));
}

#[test]
fn nested_image_round_trip() {
    let mut doc = Doc::default();
    doc.paras[0].floating.push(Picture{
        data:Arc::from(glib::base64_decode("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=")),
        kind:"png",width:120.,height:60.,x:0.,y:2.,centered:true,inner:[2.,3.,48.,40.],opacity:80,
    });
    let copy = exchange(&doc, "nested-picture");
    assert_eq!(copy.paras[0].floating, doc.paras[0].floating);
}

// Page frames live directly under office:text. Keep the local raster alternative
// when a producer supplies both a vector image and a PNG fallback.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PageImage {
    page: u32,
    rect: [f64; 4],
    png: Arc<[u8]>,
    centered: bool,
}

pub(super) fn page_images(
    root: Node,
    z: &mut Archive,
    styles: &Styles,
    budget: &mut usize,
) -> Result<Vec<PageImage>> {
    let mut result = Vec::new();
    for frame in root
        .children()
        .filter(|n| n.has_tag_name("frame") && attr(*n, "anchor-type") == "page")
    {
        let Some(page) = attr(frame, "anchor-page-number")
            .parse::<u32>()
            .ok()
            .filter(|v| (1..=10000).contains(v))
        else {
            continue;
        };
        let rect =
            ["x", "y", "width", "height"].map(|key| length(attr(frame, key)).unwrap_or_default());
        if rect[2] <= 0. || rect[3] <= 0. || rect.iter().any(|v| !v.is_finite() || v.abs() > 10000.)
        {
            continue;
        }
        for img in frame.children().filter(|n| n.has_tag_name("image")) {
            let path = attr(img, "href").trim_start_matches("./");
            if !path.starts_with("Pictures/")
                || path.contains("..")
                || !path.to_ascii_lowercase().ends_with(".png")
                || z.index_for_name(path).is_none()
            {
                continue;
            }
            let size = z.by_name(path).map_err(err)?.size() as usize;
            *budget = budget.checked_sub(size).ok_or("ODT · page images")?;
            let data = part(z, path)?;
            if !data.starts_with(b"\x89PNG\r\n\x1a\n") {
                continue;
            }
            result.push(PageImage {
                page,
                rect,
                png: data.into(),
                centered: graphic(styles, frame, "horizontal-pos") == "center",
            });
            break;
        }
    }
    Ok(result)
}

pub(super) fn write_pages<'a>(
    images: &'a [PageImage],
    body: &mut String,
    styles: &mut String,
    pics: &mut Vec<(String, &'a [u8])>,
) {
    for (i, image) in images.iter().enumerate() {
        let [x, y, w, h] = image.rect;
        let file = format!("Pictures/page{i}.png");
        let pos = if image.centered {
            "center"
        } else {
            "from-left"
        };
        *styles += &format!(
            r#"<style:style style:name="PageFrame{i}" style:family="graphic"><style:graphic-properties style:wrap="dynamic" style:horizontal-pos="{pos}" style:horizontal-rel="page" style:vertical-pos="from-top" style:vertical-rel="page"/></style:style>"#
        );
        *body += &format!(
            r#"<draw:frame draw:style-name="PageFrame{i}" text:anchor-type="page" text:anchor-page-number="{}" svg:x="{x}pt" svg:y="{y}pt" svg:width="{w}pt" svg:height="{h}pt"><draw:image xlink:href="{file}" xlink:type="simple" xlink:show="embed" xlink:actuate="onLoad"/></draw:frame>"#,
            image.page
        );
        pics.push((file, &image.png));
    }
}
