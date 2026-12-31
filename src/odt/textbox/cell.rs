use super::*;

// Retain typed data independently of the displayed paragraphs. Expressions
// are data for the receiving application and are never executed on import.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Cell {
    pub covered: bool,
    pub columns: usize,
    pub last_row: usize,
    pub fill: Option<u32>,
    pub stroke: Option<(f64, u32)>,
    pub padding: f64,
    formula: String,
    props: String,
    attrs: String,
    number: Option<(String, String)>,
}
fn attribute(out: &mut String, key: &str, value: &str) {
    if !value.is_empty() {
        *out += &format!(r#" {key}="{}""#, esc(value));
    }
}
impl Cell {
    pub(super) fn numeric(&self) -> bool {
        self.number.is_some()
    }
    pub(super) fn read(n: Node, styles: &Styles, col: usize, count: usize) -> Option<Self> {
        let covered = n.has_tag_name("covered-table-cell");
        let span = |key| match attr(n, key) {
            "" => Some(1),
            s => s.parse::<usize>().ok().filter(|v| (1..=4096).contains(v)),
        };
        let columns = span("number-columns-spanned")?;
        let rows = span("number-rows-spanned")?;
        if col + columns > count {
            return None;
        }
        let row = n.parent_element()?;
        let last_row = row
            .next_siblings()
            .filter(|v| v.has_tag_name("table-row"))
            .nth(rows - 1)?
            .range()
            .start;
        let mut attrs = String::new();
        if !covered {
            if columns > 1 {
                attribute(
                    &mut attrs,
                    "table:number-columns-spanned",
                    &columns.to_string(),
                );
            }
            if rows > 1 {
                attribute(&mut attrs, "table:number-rows-spanned", &rows.to_string());
            }
        }
        let formula = attr(n, "formula");
        if formula.starts_with("ooow:") {
            attrs += r#" xmlns:ooow="http://openoffice.org/2004/writer""#;
        }
        attribute(&mut attrs, "table:formula", formula);
        let kind = attr(n, "value-type");
        let mut number = None;
        if !kind.is_empty() {
            attribute(&mut attrs, "office:value-type", kind);
            for key in [
                "value",
                "boolean-value",
                "date-value",
                "time-value",
                "currency",
            ] {
                let v = attr(n, key);
                if key == "value" && !v.is_empty() && kind == "float" {
                    let text = n
                        .descendants()
                        .filter(Node::is_text)
                        .filter_map(|t| t.text())
                        .collect::<String>();
                    number = Some((v.into(), text));
                } else {
                    attribute(&mut attrs, &format!("office:{key}"), v);
                }
            }
        }
        let mut values = std::collections::BTreeMap::new();
        let mut name = attr(n, "style-name");
        for _ in 0..16 {
            let Some(&style) = styles.get(name) else {
                break;
            };
            if let Some(prop) = style
                .children()
                .find(|v| v.has_tag_name("table-cell-properties"))
            {
                for a in prop.attributes() {
                    let key = a.name();
                    let prefix = match key {
                        "background-color" | "padding" | "padding-left" | "padding-right"
                        | "padding-top" | "padding-bottom" | "border" | "border-left"
                        | "border-right" | "border-top" | "border-bottom" => "fo",
                        "border-line-width"
                        | "border-line-width-left"
                        | "border-line-width-right"
                        | "border-line-width-top"
                        | "border-line-width-bottom"
                        | "vertical-align"
                        | "shadow"
                        | "diagonal-bl-tr"
                        | "diagonal-tl-br" => "style",
                        "writing-mode"
                            if matches!(a.value(), "lr-tb" | "rl-tb" | "tb-rl" | "tb-lr") =>
                        {
                            "style"
                        }
                        _ => continue,
                    };
                    if a.value().len() <= 128 {
                        values.entry(key).or_insert((prefix, a.value()));
                    }
                }
            }
            name = attr(style, "parent-style-name");
            if name.is_empty() {
                break;
            }
        }
        let mut props = String::new();
        for (k, (prefix, v)) in &values {
            attribute(&mut props, &format!("{prefix}:{k}"), v);
        }
        let fill = values
            .get("background-color")
            .and_then(|v| v.1.strip_prefix('#'))
            .filter(|v| v.len() == 6)
            .and_then(|s| u32::from_str_radix(s, 16).ok());
        let edges = cells::read(n, styles);
        let padding = edges
            .as_ref()
            .and_then(|v| v.padding)
            .unwrap_or(3.)
            .clamp(0., 72.);
        let stroke = edges
            .and_then(|v| v.borders.into_iter().flatten().next())
            .map(|(w, c, _)| (w, c))
            .or_else(|| (!values.contains_key("border")).then_some((0.5, 0x999999)));
        Some(Self {
            covered,
            columns,
            last_row,
            formula: formula.into(),
            attrs,
            props,
            number,
            fill,
            stroke,
            padding,
        })
    }
    pub(super) fn open(&self, name: &str, styles: &mut String, edit: Option<&str>) -> String {
        let tag = if self.covered {
            "covered-table-cell"
        } else {
            "table-cell"
        };
        let mut out = format!("<table:{tag}{}", self.attrs);
        if let Some((raw, old)) = &self.number {
            let value = edit
                .filter(|s| s != old && s.parse::<f64>().is_ok_and(f64::is_finite))
                .unwrap_or(raw);
            attribute(&mut out, "office:value", value);
        }
        if !self.props.is_empty() {
            *styles += &format!(
                r#"<style:style style:name="{name}" style:family="table-cell"><style:table-cell-properties{}/></style:style>"#,
                self.props
            );
            attribute(&mut out, "table:style-name", name);
        }
        out.push('>');
        out
    }
}

// Only refresh unformatted, directly referenced numeric inputs. Never infer
// cached results from formatted strings, other formulas or external ranges.
fn address(s: &str) -> Option<(usize, usize)> {
    let split = s.find(|c: char| c.is_ascii_digit())?;
    let (letters, digits) = s.split_at(split);
    let mut col = 0;
    for c in letters.bytes() {
        if !c.is_ascii_uppercase() {
            return None;
        }
        col = 26 * col + usize::from(c - b'A' + 1);
        if col > 256 {
            return None;
        }
    }
    Some((
        digits.parse::<usize>().ok()?.checked_sub(1)?,
        col.checked_sub(1)?,
    ))
}
fn sum_range(expr: &str) -> Option<((usize, usize), (usize, usize))> {
    let (a, b) = if let Some(s) = expr.strip_prefix("ooow:") {
        let (op, args) = s.trim().split_once(' ')?;
        if !op.eq_ignore_ascii_case("sum") {
            return None;
        }
        args.trim()
            .strip_prefix('<')?
            .strip_suffix('>')?
            .split_once(':')?
    } else {
        expr.strip_prefix("of:=SUM([.")?
            .strip_suffix("])")?
            .split_once(":.")?
    };
    let (a, b) = (address(a)?, address(b)?);
    (a.0 <= b.0 && a.1 <= b.1 && b.0 < 4096).then_some((a, b))
}

pub(in crate::odt) fn refresh_sums(doc: &Doc) -> std::borrow::Cow<'_, Doc> {
    let mut changes = vec![];
    let mut budget = 65536usize;
    let mut base = 0;
    for (para, text) in doc.paras.iter().zip(doc.text.split('\n')) {
        let mut at = base;
        base += text.len() + 1;
        let Some(frame) = &para.odt_box_frame else {
            continue;
        };
        let mut rows = HashMap::new();
        let mut inputs = HashMap::new();
        let mut sums = vec![];
        for (block, value) in frame.blocks.iter().zip(text.split('\u{2029}')) {
            let range = at..at + value.len();
            at = range.end + 3;
            let path = &block.path;
            let (Some(table), Some((row, col, _)), Some(cell)) =
                (path.table_id(), path.cell, path.data.as_ref())
            else {
                continue;
            };
            let indices = rows.entry(table).or_insert_with(HashMap::new);
            let index = indices.len();
            let index = *indices.entry(row).or_insert(index);
            let Some((cached, display)) = &cell.number else {
                continue;
            };
            if display.parse::<f64>().ok() != cached.parse::<f64>().ok() {
                continue;
            }
            if let Some((a, b)) = sum_range(&cell.formula) {
                if value == display {
                    sums.push((table, a, b, range));
                }
            } else if cell.formula.is_empty()
                && let Ok(n) = value.parse::<f64>()
                && n.is_finite()
            {
                inputs.insert((table, index, col), (n, value != display));
            }
        }
        'sum: for (table, a, b, range) in sums {
            let mut total = 0.;
            let mut changed = false;
            for r in a.0..=b.0 {
                for c in a.1..=b.1 {
                    if budget == 0 {
                        return std::borrow::Cow::Borrowed(doc);
                    }
                    budget -= 1;
                    let Some(&(n, edit)) = inputs.get(&(table, r, c)) else {
                        continue 'sum;
                    };
                    total += n;
                    changed |= edit;
                }
            }
            if changed && total.is_finite() && changes.len() < 256 {
                changes.push((range, total.to_string()));
            }
        }
    }
    let mut result = std::borrow::Cow::Borrowed(doc);
    for (r, v) in changes.into_iter().rev() {
        result.to_mut().replace(r.clone(), &v, &doc.font(r.start));
    }
    result
}

#[test]
fn edited_frame_totals_and_spans() {
    let path = std::env::temp_dir().join(format!("{}.odt", glib::uuid_string_random()));
    let styles = r##"<style:style style:name="Accent" style:family="table-cell"><style:table-cell-properties fo:background-color="#BFE0FA" fo:border="1pt solid #113377" fo:padding="4pt"/></style:style>"##;
    let body = r#"<text:p><draw:frame text:anchor-type="paragraph" svg:width="10cm"><draw:text-box><table:table table:name="Data"><table:table-column table:number-columns-repeated="2"/>
    <table:table-row><table:table-cell office:value-type="float" office:value="12"><text:p>12</text:p></table:table-cell><table:table-cell office:value-type="float" office:value="30"><text:p>30</text:p></table:table-cell></table:table-row>
    <table:table-row><table:table-cell table:style-name="Accent" table:number-columns-spanned="2" xmlns:ooow="http://openoffice.org/2004/writer" table:formula="ooow:sum &lt;A1:B1&gt;" office:value-type="float" office:value="42"><text:p>42</text:p></table:table-cell><table:covered-table-cell/></table:table-row>
    </table:table></draw:text-box></draw:frame></text:p>"#;
    std::fs::write(
        &path,
        package(
            "text",
            content("text", styles, body),
            &paper_styles(&Section::default(), "en-US"),
            &[],
        )
        .unwrap(),
    )
    .unwrap();
    let mut d = open(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    d.replace(0..2, "105", &d.font(0));
    let copy = exchange(&exchange(&d, "edited.odt"), "edited-again.odt");
    let blocks = &copy.paras[0].odt_box_frame.as_ref().unwrap().blocks;
    let sum = blocks[2].path.data.as_ref().unwrap();
    assert_eq!(sum.number.as_ref().unwrap(), &("135".into(), "135".into()));
    assert_eq!(sum.formula, "ooow:sum <A1:B1>");
    assert_eq!(sum.columns, 2);
    assert_eq!(sum.fill, Some(0xbfe0fa));
    assert_eq!(sum.padding, 4.);
    assert!(blocks[3].path.data.as_ref().unwrap().covered);
    assert_eq!(sum_range("of:=SUM([.A1:.B1])"), Some(((0, 0), (0, 1))));
}
