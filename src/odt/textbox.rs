use super::*;

// Only retain the wrapper when the entire editable paragraph belongs to
// one frame. Mixed content must stay outside the frame on export.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TextBox {
    dimensions: Vec<(&'static str, String)>,
    properties: Vec<(&'static str, String)>,
    minimum: Option<f64>,
}
pub(super) fn read(n: Node, styles: &Styles) -> Option<TextBox> {
    let mut children = n
        .children()
        .filter(|c| c.is_element() || c.text().is_some_and(|t| !t.trim().is_empty()));
    let frame = children.next()?;
    if children.next().is_some()
        || !frame.has_tag_name("frame")
        || attr(frame, "anchor-type") != "paragraph"
        || !attr(frame, "transform").is_empty()
    {
        return None;
    }
    let container = frame.children().find(|x| x.has_tag_name("text-box"))?;
    let mut lines = container.children().filter(|x| x.is_element());
    if !lines.next()?.has_tag_name("p")
        || lines.next().is_some()
        || container.descendants().any(|x| x.has_tag_name("frame"))
    {
        return None;
    }
    let mut dimensions = Vec::new();
    for key in [
        "svg:x",
        "svg:y",
        "svg:width",
        "svg:height",
        "style:rel-width",
        "style:rel-height",
    ] {
        let value = attr(frame, key.split_once(':')?.1);
        if length(value).is_some()
            || value
                .strip_suffix('%')
                .and_then(|s| s.parse::<u16>().ok())
                .is_some()
        {
            dimensions.push((key, value.into()));
        }
    }
    length(attr(frame, "width"))?;
    let minimum = length(attr(container, "min-height"));
    let mut properties = Vec::new();
    let mut name = attr(frame, "style-name");
    for _ in 0..16 {
        let Some(&style) = styles.get(name) else {
            break;
        };
        if let Some(prop) = style
            .children()
            .find(|v| v.has_tag_name("graphic-properties"))
        {
            for key in [
                "style:vertical-pos",
                "style:vertical-rel",
                "style:horizontal-pos",
                "style:horizontal-rel",
                "style:wrap",
                "style:run-through",
                "fo:background-color",
                "fo:border",
                "fo:padding",
                "fo:padding-left",
                "fo:padding-right",
                "fo:padding-top",
                "fo:padding-bottom",
                "loext:writing-mode",
                "loext:rel-height-rel",
                "loext:rel-width-rel",
            ] {
                let local = key.split_once(':')?.1;
                let v = if key.starts_with("loext:") {
                    prop.attribute((
                        "urn:org:documentfoundation:names:experimental:office:xmlns:loext:1.0",
                        local,
                    ))
                    .unwrap_or("")
                } else {
                    attr(prop, local)
                };
                if !v.is_empty() && v.len() <= 100 && !properties.iter().any(|(k, _)| *k == key) {
                    properties.push((key, v.to_owned()));
                }
            }
        }
        name = attr(style, "parent-style-name");
        if name.is_empty() {
            break;
        }
    }
    Some(TextBox {
        dimensions,
        properties,
        minimum,
    })
}
impl TextBox {
    pub(super) fn open(&self, i: usize, body: &mut String, styles: &mut String) {
        let attrs = |values: &[(&str, String)]| {
            values
                .iter()
                .map(|(k, v)| format!(r#" {k}="{}""#, esc(v)))
                .collect::<String>()
        };
        *styles += &format!(
            r#"<style:style style:name="Box{i}" style:family="graphic" style:parent-style-name="Frame"><style:graphic-properties xmlns:loext="urn:org:documentfoundation:names:experimental:office:xmlns:loext:1.0"{}/></style:style>"#,
            attrs(&self.properties)
        );
        let min = self
            .minimum
            .map(|v| format!(r#" fo:min-height="{v}pt""#))
            .unwrap_or_default();
        *body += &format!(
            r#"<draw:frame draw:style-name="Box{i}" text:anchor-type="paragraph"{}><draw:text-box{min}><text:p>"#,
            attrs(&self.dimensions)
        );
    }
}
#[test]
fn editable_frame() {
    let mut d = Doc::default();
    d.append("Texto", &Default::default());
    d.paras[0].odt_box_frame = Some(TextBox {
        dimensions: vec![("svg:width", "3cm".into())],
        minimum: Some(25.),
        properties: vec![
            ("fo:border", "1pt solid #000000".into()),
            ("loext:writing-mode", "bt-lr".into()),
        ],
    });
    let copy = exchange(&d, "editable-frame");
    assert_eq!(copy.text, d.text);
    assert_eq!(copy.paras[0].odt_box_frame, d.paras[0].odt_box_frame);
}
