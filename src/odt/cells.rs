use super::*;
use table::CellBox;
const SIDES: [&str; 4] = ["border-left", "border-right", "border-top", "border-bottom"];
pub(super) fn read(cell: Node, styles: &Styles) -> Option<CellBox> {
    let props = styles
        .get(attr(cell, "style-name"))?
        .children()
        .find(|n| n.has_tag_name("table-cell-properties"))?;
    let padding = length(attr(props, "padding")).filter(|n| *n >= 0.);
    let side_padding = SIDES.map(|side| {
        length(attr(props, &side.replace("border", "padding")))
            .filter(|v| v.is_finite() && *v >= 0.)
    });
    let double_widths = SIDES.map(|side| {
        let raw = attr(props, &side.replace("border", "border-line-width"));
        let raw = if raw.is_empty() {
            attr(props, "border-line-width")
        } else {
            raw
        };
        let mut iter = raw.split_whitespace();
        let widths = [
            length(iter.next()?)?,
            length(iter.next()?)?,
            length(iter.next()?)?,
        ];
        (iter.next().is_none() && widths.iter().all(|x| x.is_finite() && *x >= 0.))
            .then_some(widths)
    });
    let borders = SIDES.map(|side| {
        let v = attr(props, side);
        let mut parts = if v.is_empty() {
            attr(props, "border")
        } else {
            v
        }
        .split_whitespace();
        let w = length(parts.next()?)?;
        if !w.is_finite() || w <= 0. {
            return None;
        }
        let token = parts.next()?;
        let kind = [
            "solid",
            "double",
            "double-thin",
            "dashed",
            "dotted",
            "fine-dashed",
            "dash-dot",
            "dash-dot-dot",
            "groove",
            "ridge",
            "inset",
            "outset",
        ]
        .into_iter()
        .find(|v| *v == token)?;
        let rgb = parts.next()?.strip_prefix('#')?;
        if rgb.len() != 6 {
            return None;
        }
        Some((w, u32::from_str_radix(rgb, 16).ok()?, kind))
    });
    let writing_mode = ["bt-lr", "tb-rl", "tb-rl90", "lr-tb", "rl-tb"]
        .into_iter()
        .find(|m| *m == attr(props, "writing-mode"));
    (writing_mode.is_some()
        || side_padding.iter().any(Option::is_some)
        || padding.is_some()
        || borders.iter().any(Option::is_some))
    .then_some(CellBox {
        padding,
        side_padding,
        double_widths,
        borders,
        writing_mode,
    })
}

pub(super) fn write(v: &CellBox, styles: &mut String, i: usize, j: usize) -> String {
    let key = format!("Cell{i}_{j}");
    *styles += &format!(
        r#"<style:style style:name="{key}" style:family="table-cell"><style:table-cell-properties"#
    );
    if let Some(mode) = v.writing_mode {
        if matches!(mode, "bt-lr" | "tb-rl90") {
            *styles += &format!(
                r#" xmlns:loext="urn:org:documentfoundation:names:experimental:office:xmlns:loext:1.0" loext:writing-mode="{mode}""#
            );
        } else {
            *styles += &format!(r#" style:writing-mode="{mode}""#);
        }
    }
    if let Some(p) = v.padding {
        *styles += &format!(r#" fo:padding="{p}pt""#);
    }
    for (i, (side, edge)) in SIDES.iter().zip(v.borders).enumerate() {
        if let Some(p) = v.side_padding[i] {
            *styles += &format!(r#" fo:{}="{p}pt""#, side.replace("border", "padding"));
        }
        if let Some((_, _, "double")) = edge
            && let Some([a, b, c]) = v.double_widths[i]
        {
            *styles += &format!(
                r#" style:{}="{a}pt {b}pt {c}pt""#,
                side.replace("border", "border-line-width")
            );
        }
        let line = edge.map_or_else(
            || "none".to_string(),
            |(w, rgb, kind)| format!("{w}pt {kind} #{rgb:06x}"),
        );
        *styles += &format!(r#" fo:{side}="{line}""#);
    }
    *styles += "/></style:style>";
    format!(r#" table:style-name="{key}""#)
}

#[test]
fn header_and_body_stay_together() {
    let mut doc = Doc::default();
    doc.text = "A\nB".into();
    doc.paras = vec![Para::default(); 2];
    doc.writer_legacy_spacing = true;
    doc.writer_cell_spacing = true;
    for (i, p) in doc.paras.iter_mut().enumerate() {
        let mut row = table::GridRow {
            repeat: i == 0,
            start: i == 0,
            height: 56.,
            ..Default::default()
        }
        .normalized(1);
        row.cells[0].odt_box = Some(CellBox {
            padding: Some(3.),
            writing_mode: Some("bt-lr"),
            borders: [Some((1., 0x123456, "double")); 4],
            side_padding: [Some(4.), None, None, None],
            double_widths: [Some([0.25, 0.5, 0.25]); 4],
        });
        p.table = Some(row);
    }
    let copy = exchange(&doc, "header-box");
    assert!(copy.writer_cell_spacing);
    assert_eq!(copy.paras[0].table.as_ref().unwrap().height, 56.);
    assert!(!copy.table_start(1));
    assert!(copy.paras[0].table.as_ref().unwrap().repeat);
    assert_eq!(
        copy.paras[1].table.as_ref().unwrap().cells,
        doc.paras[1].table.as_ref().unwrap().cells
    );
}
