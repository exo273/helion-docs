use super::*;
use std::{collections::BTreeMap, sync::Arc};

// Shared by runs. Keep compound widths in their original units to avoid
// rounding away the hairline of a double border.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Edges(Option<Arc<BTreeMap<String, String>>>);
impl Edges {
    pub(super) fn merge(&mut self, n: Node) {
        // A local shorthand replaces inherited sides, regardless of XML attribute order.
        if let Some(edges) = self.0.as_mut() {
            for base in ["padding", "border", "border-line-width"] {
                if n.attributes()
                    .any(|a| a.name() == base && a.value().len() <= 192)
                {
                    Arc::make_mut(edges).retain(|k, _| {
                        !["left", "right", "top", "bottom"]
                            .iter()
                            .any(|side| k.ends_with(&format!(":{base}-{side}")))
                    });
                }
            }
        }
        for a in n.attributes() {
            let key = a.name();
            let base = key
                .rsplit_once('-')
                .filter(|(_, side)| matches!(*side, "left" | "right" | "top" | "bottom"))
                .map_or(key, |(k, _)| k);
            let ns = match base {
                "padding" | "border" => "fo",
                "border-line-width" => "style",
                "shadow" if key == base => "style",
                _ => continue,
            };
            if a.value().len() > 192 {
                continue;
            }
            // Writer character edges are extensions in ODF 1.3. Paragraph edges are standard.
            let ns = if n.has_tag_name("text-properties") {
                "loext"
            } else {
                ns
            };
            let map = Arc::make_mut(self.0.get_or_insert_with(Default::default));
            map.insert(format!("{ns}:{key}"), a.value().to_string());
        }
    }
    pub(super) fn xml(&self) -> String {
        self.0
            .iter()
            .flat_map(|v| v.iter())
            .map(|(k, v)| format!(r#" {k}="{}""#, esc(v)))
            .collect()
    }
}
#[test]
fn borders_are_independent() {
    let xml=Document::parse(r##"<root><paragraph-properties border="2pt double #000000" border-line-width="0.5pt 1pt 0.5pt"/><text-properties border-left="1pt dashed #ff0000" padding-left="2pt" shadow="#aaaaaa 1pt 1pt"/></root>"##).unwrap();
    let mut doc = Doc::default();
    let p = &mut doc.paras[0];
    properties(
        &Styles {
            named: HashMap::new(),
            faces: HashMap::new(),
        },
        xml.root_element(),
        p,
        false,
    );
    let copy = exchange(&doc, "edges.odt");
    assert_eq!(copy.paras[0].odt_edges, doc.paras[0].odt_edges);
    assert_eq!(copy.paras[0].font.odt_edges, doc.paras[0].font.odt_edges);
    assert!(
        copy.paras[0]
            .font
            .odt_edges
            .xml()
            .contains("loext:border-left")
    );
}

impl Edges {
    pub(crate) fn visible(&self) -> bool {
        self.0.is_some()
    }
    pub(crate) fn draw(&self, c: &gtk::cairo::Context, x: f64, y: f64, w: f64, h: f64) {
        let Some(map) = &self.0 else { return };
        let get = |key: &str| map.get(key).map(String::as_str);
        let sides = ["left", "right", "top", "bottom"];
        let side = |prop: &str, i: usize| {
            get(&format!("loext:{prop}-{}", sides[i])).or_else(|| get(&format!("loext:{prop}")))
        };
        let [l, r, t, b] = [0, 1, 2, 3].map(|i| {
            side("padding", i)
                .and_then(length)
                .unwrap_or(0.)
                .clamp(0., h)
        });
        let (x, y, w, h) = (x - l, y - t, w + l + r, h + t + b);
        let color = |s: &str| {
            let s = s.strip_prefix('#')?;
            let v = u32::from_str_radix(s, 16).ok()?;
            (s.len() == 6).then(|| {
                (
                    ((v >> 16) & 255) as f64 / 255.,
                    ((v >> 8) & 255) as f64 / 255.,
                    (v & 255) as f64 / 255.,
                )
            })
        };
        let _ = c.save();
        if let Some(shadow) = get("loext:shadow") {
            let mut parts = shadow.split_whitespace();
            if let (Some((r, g, b)), Some(dx), Some(dy)) = (
                parts.next().and_then(color),
                parts.next().and_then(length),
                parts.next().and_then(length),
            ) {
                c.set_source_rgb(r, g, b);
                let (dx, dy) = (dx.clamp(-w, w), dy.clamp(-h, h));
                c.rectangle(if dx < 0. { x + dx } else { x + w }, y + dy, dx.abs(), h);
                c.rectangle(x + dx, if dy < 0. { y + dy } else { y + h }, w, dy.abs());
                let _ = c.fill();
            }
        }
        for (i, (a, b, u, v)) in [
            (x, y, x, y + h),
            (x + w, y, x + w, y + h),
            (x, y, x + w, y),
            (x, y + h, x + w, y + h),
        ]
        .into_iter()
        .enumerate()
        {
            let Some(raw) = side("border", i) else {
                continue;
            };
            let mut it = raw.split_whitespace();
            let Some(width) = it.next().and_then(length).filter(|&n| n > 0.) else {
                continue;
            };
            let kind = it.next().unwrap_or("");
            if matches!(kind, "none" | "hidden") {
                continue;
            }
            let (r, g, bk) = it.next().and_then(color).unwrap_or_default();
            let width = width.min(h);
            let strokes = match kind {
                "double" | "double-thin" => 3,
                "groove" | "ridge" | "inset" | "outset" => 2,
                _ => 1,
            };
            let dash: &[f64] = match kind {
                "dashed" => &[4., 2.],
                "fine-dashed" => &[2., 1.],
                "dotted" => &[1., 1.],
                "dash-dot" => &[4., 2., 1., 2.],
                "dash-dot-dot" => &[4., 2., 1., 2., 1., 2.],
                _ => &[],
            };
            c.set_dash(
                &dash.iter().map(|k| k * width.max(0.2)).collect::<Vec<_>>(),
                0.,
            );
            c.set_line_width(width / strokes as f64);
            for j in 0..strokes {
                if strokes == 3 && j == 1 {
                    continue;
                }
                let off = width * ((j as f64 + 0.5) / strokes as f64 - 0.5);
                let (dx, dy) = if i < 2 { (off, 0.) } else { (0., off) };
                if strokes == 2 && ((j == 0) ^ matches!(kind, "ridge" | "outset")) {
                    c.set_source_rgb(r * 0.58, g * 0.58, bk * 0.58);
                } else {
                    c.set_source_rgb(r, g, bk);
                }
                c.move_to(a + dx, b + dy);
                c.line_to(u + dx, v + dy);
                let _ = c.stroke();
            }
        }
        let _ = c.restore();
    }
}
#[test]
fn paint_respects_side_override() {
    use gtk::cairo::{Context, Format, ImageSurface};
    let xml = Document::parse(
        r#"<text-properties border="2pt solid #ff0000" border-right="none" padding-left="2pt"/>"#,
    )
    .unwrap();
    let mut edges = Edges::default();
    edges.merge(xml.root_element());
    let mut img = ImageSurface::create(Format::A8, 40, 40).unwrap();
    edges.draw(&Context::new(&img).unwrap(), 10., 10., 20., 20.);
    let bytes = img.data().unwrap();
    assert_eq!(bytes[20 * 40 + 8], 255);
    assert_eq!(bytes[20 * 40 + 30], 0);
}
