use super::*;
use std::{collections::BTreeMap, sync::Arc};

// Shared by runs. Keep compound widths in their original units to avoid
// rounding away the hairline of a double border.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Edges(Option<Arc<BTreeMap<String, String>>>);
impl Edges {
    pub(super) fn merge(&mut self, n: Node) {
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
