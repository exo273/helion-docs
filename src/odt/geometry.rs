use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Shape {
    kind: &'static str,
    rect: [f64; 4],
    fill: String,
    page_relative: bool,
    bottom: bool,
    pub(crate) behind: bool,
    pub(crate) z: u32,
}
impl Shape {
    // Keep the offset in document space, resolve only for the current page.
    pub(crate) fn placed(&self, paper: &Paper) -> Self {
        let mut out = self.clone();
        if self.bottom {
            out.rect[1] += paper.h - paper.margins[3];
            out.bottom = false;
        }
        out
    }

    pub(crate) fn draw(&self, c: &gtk::cairo::Context, left: f64, top: f64) {
        let [x, y, w, h] = self.rect;
        if w <= 0. || h <= 0. {
            return;
        }
        let _ = c.save();
        c.translate(left + x, if self.page_relative { y } else { top + y });
        c.new_path();
        match self.kind {
            "ellipse" | "oval" => {
                let _ = c.save();
                c.scale(w * 0.5, h * 0.5);
                c.arc(1., 1., 1., 0., std::f64::consts::TAU);
                let _ = c.restore();
            }
            "isosceles-triangle" => {
                c.move_to(w * 0.5, 0.);
                c.line_to(w, h);
                c.line_to(0., h);
                c.close_path();
            }
            _ => c.rectangle(0., 0., w, h),
        }
        let rgb = u32::from_str_radix(self.fill.trim_start_matches('#'), 16).unwrap_or_default();
        let channel = |shift: u32| ((rgb >> shift) & 255) as f64 / 255.;
        c.set_source_rgb(channel(16), channel(8), channel(0));
        let _ = c.fill_preserve();
        c.set_source_rgb(52. / 255., 101. / 255., 164. / 255.);
        c.set_line_width(0.5);
        let _ = c.stroke();
        let _ = c.restore();
    }
}
fn path(kind: &str) -> Option<(&'static str, &'static str)> {
    Some(match kind {
        "rectangle" => ("rectangle", "M 0 0 L 21600 0 21600 21600 0 21600 0 0 Z N"),
        "ellipse" => ("ellipse", "U 10800 10800 10800 10800 0 360 Z N"),
        "isosceles-triangle" => ("isosceles-triangle", "M 10800 0 L 21600 21600 0 21600 Z N"),
        _ => return None,
    })
}
pub(super) fn read(n: Node, styles: &Styles, paper: &Paper, default_fill: &str) -> Option<Shape> {
    if attr(n, "anchor-type") != "paragraph"
        || !attr(n, "transform").is_empty()
        || n.descendants()
            .any(|v| v.is_text() && !v.text().unwrap_or("").trim().is_empty())
    {
        return None;
    }
    let primitive = matches!(n.tag_name().name(), "rect" | "ellipse");
    let kind = if primitive {
        if n.has_tag_name("rect") {
            "rect"
        } else {
            "oval"
        }
    } else {
        let geo = n.children().find(|v| v.has_tag_name("enhanced-geometry"))?;
        path(attr(geo, "type"))?.0
    };
    let prop = styles
        .get(attr(n, "style-name"))?
        .children()
        .find(|v| v.has_tag_name("graphic-properties"))?;
    let fill = attr(prop, "fill-color");
    let fill = if primitive && fill.is_empty() {
        default_fill
    } else {
        fill
    };
    if primitive && attr(prop, "fill") == "none" {
        return None;
    }
    if fill.len() != 7
        || !fill.starts_with('#')
        || !fill[1..].bytes().all(|b| b.is_ascii_hexdigit())
    {
        return None;
    }
    let mut rect = ["x", "y", "width", "height"].map(|k| length(attr(n, k)).unwrap_or_default());
    if rect[2] <= 0. || rect[3] <= 0. {
        return None;
    }
    let reference = attr(prop, "vertical-rel");
    // Writer uses loext. Export standard page coordinates and remember
    // our reference in the generated style name for subsequent edits.
    let saved = reference == "page"
        && attr(n, "style-name").starts_with("Shape")
        && attr(n, "style-name").ends_with("_HelionBottom");
    if saved {
        rect[1] -= paper.h - paper.margins[3];
    }
    Some(Shape {
        bottom: saved || reference == "page-content-bottom",
        page_relative: matches!(
            reference,
            "page" | "page-content-top" | "page-content-bottom"
        ),
        kind,
        rect,
        fill: fill.into(),
        behind: attr(prop, "run-through") == "background",
        z: attr(n, "z-index").parse().unwrap_or_default(),
    })
}
pub(super) fn write(
    shape: &Shape,
    paper: &Paper,
    key: &str,
    body: &mut String,
    styles: &mut String,
) {
    let key = if shape.bottom {
        format!("{key}_HelionBottom")
    } else {
        key.into()
    };
    let [x, y, w, h] = shape.placed(paper).rect;
    let layer = if shape.behind {
        "background"
    } else {
        "foreground"
    };
    let vertical = if shape.page_relative {
        "page"
    } else {
        "paragraph"
    };
    *styles += &format!(
        r##"<style:style style:name="{key}" style:family="graphic"><style:graphic-properties draw:fill="solid" draw:fill-color="{}" svg:stroke-color="#3465a4" style:wrap="run-through" style:run-through="{layer}" style:vertical-pos="from-top" style:vertical-rel="{vertical}" style:horizontal-pos="from-left" style:horizontal-rel="paragraph"/></style:style>"##,
        shape.fill
    );
    if matches!(shape.kind, "rect" | "oval") {
        let tag = if shape.kind == "rect" {
            "rect"
        } else {
            "ellipse"
        };
        *body += &format!(
            r#"<draw:{tag} draw:style-name="{key}" text:anchor-type="paragraph" draw:z-index="{}" svg:x="{x}pt" svg:y="{y}pt" svg:width="{w}pt" svg:height="{h}pt"><text:p/></draw:{tag}>"#,
            shape.z
        );
        return;
    }
    let Some((kind, commands)) = path(shape.kind) else {
        return;
    };
    *body += &format!(
        r#"<draw:custom-shape draw:style-name="{key}" text:anchor-type="paragraph" draw:z-index="{}" svg:x="{x}pt" svg:y="{y}pt" svg:width="{w}pt" svg:height="{h}pt"><text:p/><draw:enhanced-geometry draw:type="{kind}" svg:viewBox="0 0 21600 21600" draw:enhanced-path="{commands}"/></draw:custom-shape>"#,
        shape.z
    );
}

#[test]
fn anchored_shapes_do_not_add_paragraphs() {
    let mut doc = Doc::default();
    for kind in ["ellipse", "rectangle", "isosceles-triangle", "rect", "oval"] {
        doc.paras[0].odt_shapes.push(Shape {
            kind,
            rect: [12., 5., 70., 40.],
            fill: "#129999".into(),
            bottom: false,
            page_relative: kind == "rect",
            behind: false,
            z: 2,
        });
    }
    let copy = exchange(&doc, "anchored-shapes");
    assert_eq!(copy.paras.len(), 1);
    assert_eq!(copy.paras[0].odt_shapes, doc.paras[0].odt_shapes);
}

#[test]
fn bottom_anchor_survives_paper_and_margin_changes() {
    let mut d = Doc::default();
    d.paras[0].odt_shapes.push(Shape {
        kind: "rect",
        rect: [0., -20., 20., 20.],
        fill: "#124812".into(),
        page_relative: true,
        bottom: true,
        behind: false,
        z: 0,
    });
    let mut d = exchange(&d, "bottom-anchor");
    d.initial.paper.h = 792.;
    d.initial.paper.margins[3] = 50.;
    let d = exchange(&d, "bottom-anchor-resized");
    let shape = &d.paras[0].odt_shapes[0];
    assert!(shape.bottom);
    assert!((shape.placed(&d.initial.paper).rect[1] - 722.).abs() < 0.01);
}
