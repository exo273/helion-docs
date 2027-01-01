use super::*;
use helion_core::cli::plan::{Build, color, matrix};
use serde::Deserialize;
use serde_json::{Value, json};
use std::path::Path;

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Style {
    font: Option<String>,
    size: Option<f64>,
    bold: Option<bool>,
    italic: Option<bool>,
    underline: Option<bool>,
    strike: Option<bool>,
    color: Option<String>,
    highlight: Option<String>,
    link: Option<String>,
}
impl Style {
    fn apply(&self, mut f: Font) -> Result<Font> {
        if let Some(v) = &self.font {
            f.family = v.clone()
        }
        if let Some(v) = self.size {
            if !(1.0..=400.).contains(&v) {
                return Err("Invalid font size".into());
            }
            f.size = v
        }
        if let Some(v) = &self.color {
            f.ink = color(v)?
        }
        if let Some(v) = &self.highlight {
            f.mark = Some(color(v)?)
        }
        if let Some(v) = &self.link {
            if !v.starts_with("https://") && !v.starts_with("http://") {
                return Err("Expected HTTP(S) link".into());
            }
            f.link = Some(v.clone())
        }
        f.bold = self.bold.unwrap_or(f.bold);
        f.italic = self.italic.unwrap_or(f.italic);
        f.underline = self.underline.unwrap_or(f.underline);
        f.strike = self.strike.unwrap_or(f.strike);
        Ok(f)
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Run {
    text: String,
    #[serde(default)]
    style: Style,
}
#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "kebab-case", deny_unknown_fields)]
enum Op {
    Page {
        paper: Option<String>,
        landscape: Option<bool>,
        margins_mm: Option<[f64; 4]>,
        header: Option<String>,
        footer: Option<String>,
        numbers: Option<bool>,
    },
    Heading {
        text: String,
        level: Option<u8>,
        align: Option<String>,
        #[serde(default)]
        style: Style,
    },
    Paragraph {
        #[serde(default)]
        text: String,
        #[serde(default)]
        runs: Vec<Run>,
        align: Option<String>,
        #[serde(default)]
        style: Style,
    },
    List {
        items: Vec<String>,
        #[serde(default)]
        numbered: bool,
        #[serde(default)]
        style: Style,
    },
    Table {
        rows: Vec<Vec<Value>>,
        #[serde(default)]
        header: bool,
        fill: Option<String>,
        #[serde(default)]
        style: Style,
    },
    Image {
        base64: String,
        alt: Option<String>,
        width_mm: Option<f64>,
    },
    Chart {
        kind: String,
        values: Vec<f64>,
        color: Option<String>,
        material: Option<String>,
        depth: Option<u8>,
        width_mm: Option<f64>,
        alt: Option<String>,
    },
    PageBreak,
}
fn text(s: &str) -> Result<()> {
    if s.contains(['\n', '\r', '\u{fffc}', '\u{2029}'])
        || s.chars().any(|c| c.is_control() && c != '\t')
    {
        return Err("Use a separate paragraph for each line".into());
    }
    Ok(())
}
fn align(s: Option<String>) -> Result<u8> {
    match s.as_deref().unwrap_or("left") {
        "left" => Ok(0),
        "center" => Ok(1),
        "right" => Ok(2),
        "justify" => Ok(3),
        _ => Err("Invalid alignment".into()),
    }
}
struct Writer {
    doc: Doc,
    new_page: bool,
    series: u32,
}
impl Writer {
    fn picture(&mut self, img: Image) -> Result<()> {
        self.line(Para::default(), "")?;
        self.doc.images.insert(self.doc.text.len(), img);
        self.doc.append("\u{fffc}", &Font::default());
        Ok(())
    }
    fn line(&mut self, mut p: Para, s: &str) -> Result<()> {
        text(s)?;
        let d = &mut self.doc;
        if !d.paras.is_empty() {
            d.append("\n", &Font::default())
        }
        p.page = std::mem::take(&mut self.new_page);
        d.append(s, &p.font);
        d.paras.push(p);
        Ok(())
    }
    fn apply(&mut self, op: Op) -> Result<()> {
        match op {
            Op::Page {
                paper,
                landscape,
                margins_mm,
                header,
                footer,
                numbers,
            } => {
                let sec = &mut self.doc.initial;
                let p = &mut sec.paper;
                if let Some(v) = paper {
                    let (_, w, h) = PAPERS
                        .iter()
                        .find(|(n, _, _)| n.split(" · ").any(|name| name.eq_ignore_ascii_case(&v)))
                        .ok_or("Unknown paper size")?;
                    p.w = pt(*w);
                    p.h = pt(*h)
                }
                if landscape.is_some_and(|v| v != (p.w > p.h)) {
                    std::mem::swap(&mut p.w, &mut p.h)
                }
                if let Some(v) = margins_mm {
                    p.margins = v.map(pt)
                }
                if !p.valid() {
                    return Err("Invalid page margins".into());
                }
                if let Some(v) = header {
                    text(&v)?;
                    sec.normal.header = v
                }
                if let Some(v) = footer {
                    text(&v)?;
                    sec.normal.footer = v
                }
                if let Some(v) = numbers {
                    sec.normal.number = v
                }
            }
            Op::Heading {
                text,
                level,
                style,
                align: a,
            } => {
                let level = level.unwrap_or(1);
                if !(1..=3).contains(&level) {
                    return Err("Heading level must be 1–3".into());
                }
                let id = format!("Heading{level}");
                let font = style.apply(styles::resolve(&self.doc.styles, &id).font())?;
                self.line(
                    Para {
                        level,
                        style_id: id,
                        font,
                        align: align(a)?,
                        keep_next: true,
                        ..Default::default()
                    },
                    &text,
                )?
            }
            Op::Paragraph {
                text: s,
                runs,
                style,
                align: a,
            } => {
                let font = style.apply(Font::default())?;
                self.line(
                    Para {
                        font: font.clone(),
                        align: align(a)?,
                        ..Default::default()
                    },
                    &s,
                )?;
                for r in runs {
                    text(&r.text)?;
                    self.doc.append(&r.text, &r.style.apply(font.clone())?)
                }
            }
            Op::List {
                items,
                numbered,
                style,
            } => {
                if items.is_empty() {
                    return Err("Empty list".into());
                }
                self.series = self
                    .series
                    .checked_add(1)
                    .filter(|x| *x < 1000000000)
                    .ok_or("Invalid list series")?;
                let font = style.apply(Font::default())?;
                for item in items {
                    self.line(
                        Para {
                            font: font.clone(),
                            list: if numbered { 2 } else { 1 },
                            series: self.series,
                            ..Default::default()
                        },
                        &item,
                    )?
                }
            }
            Op::Table {
                rows,
                header,
                fill,
                style,
            } => {
                let fill = fill.as_deref().map(color).transpose()?;
                for (i, row) in matrix(rows, 10000)?.into_iter().enumerate() {
                    let mut grid = table::GridRow::default().normalized(row.split('\t').count());
                    grid.start = i == 0;
                    grid.repeat = header && i == 0;
                    let mut font = Font::default();
                    if i == 0 {
                        font.bold = header;
                        for c in &mut grid.cells {
                            c.fill = fill
                        }
                    }
                    self.line(
                        Para {
                            table: Some(grid),
                            font: style.apply(font)?,
                            ..Default::default()
                        },
                        &row,
                    )?
                }
            }
            Op::Image {
                base64,
                alt,
                width_mm,
            } => {
                let limit = self.doc.initial.geometry().0;
                let width = width_mm.map(pt).unwrap_or(limit);
                if width <= 0. || width > limit {
                    return Err("Image wider than text column or invalid width".into());
                }
                let mut img = word::image(&gtk::glib::base64_decode(&base64), width)?;
                img.alt = alt.unwrap_or_default();
                self.picture(img)?
            }
            Op::Chart {
                kind,
                values,
                color: c,
                material,
                depth,
                width_mm,
                alt,
            } => {
                let k = match kind.as_str() {
                    "column" => "bars",
                    "bar" => "horizontalBars",
                    "plot" => "lineChart",
                    "pie" => "pie",
                    "ring" => "ring",
                    _ => return Err("Invalid chart kind".into()),
                };
                let mut src = objects::Source::sample(k);
                src.text = values
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(" ");
                if let Some(c) = c {
                    src.color = color(&c)?
                }
                if let Some(name) = material {
                    src.material = Some(
                        [
                            "Flat", "Matte", "Glass", "Frosted", "Metal", "Pearl", "Gloss",
                        ]
                        .iter()
                        .position(|&v| v == name)
                        .ok_or("Invalid material")?,
                    )
                }
                if let Some(depth) = depth {
                    if depth > 100 {
                        return Err("Invalid chart depth".into());
                    }
                    src.projection.depth = depth;
                    src.material.get_or_insert(3);
                }
                let mut img = src.render()?;
                let limit = self.doc.initial.geometry().0;
                let width = width_mm.map(pt).unwrap_or(img.w.min(limit));
                if width <= 0. || width > limit {
                    return Err("Invalid chart width".into());
                }
                img.resize(width);
                if let Some(alt) = alt {
                    img.alt = alt
                }
                self.picture(img)?
            }
            Op::PageBreak => {
                if self.doc.paras.is_empty() || self.new_page {
                    return Err("Page break needs preceding content".into());
                }
                self.new_page = true
            }
        }
        Ok(())
    }
}
pub(super) fn build(input: Option<&Path>, ext: &str, data: &[u8]) -> Build {
    let ops: Vec<Op> = serde_json::from_slice(data).map_err(|e| e.to_string())?;
    if ops.is_empty() {
        return Err("Empty plan".into());
    }
    let doc = if let Some(p) = input {
        word::open(p)?
    } else {
        Doc {
            paras: vec![],
            ..Doc::default()
        }
    };
    let series = doc.paras.iter().map(|p| p.series).max().unwrap_or(0);
    let mut w = Writer {
        doc,
        new_page: false,
        series,
    };
    for (i, op) in ops.into_iter().enumerate() {
        w.apply(op)
            .map_err(|e| format!("Operation {}: {e}", i + 1))?
    }
    let d = w.doc;
    if w.new_page || d.paras.is_empty() {
        return Err("Expected document content".into());
    }
    let pages = layout::Book::new(&d);
    let bytes = match ext {
        "docx" => word::encode(&d)?,
        "odt" => odt::encode(&d)?,
        "pdf" => pages.pdf_with_options(&d, None)?,
        "txt" => d.text.as_bytes().to_vec(),
        _ => return Err("Expected DOCX, ODT, PDF or TXT".into()),
    };
    Ok((
        bytes,
        json!({"pages":pages.len(),"paragraphs":d.paras.len(),"words":d.words(),"images":d.images.len(),"warnings":d.warnings}),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_incomplete_or_invalid_blocks() {
        for plan in [
            r#"[{"op":"page-break"}]"#,
            r#"[{"op":"paragraph","text":"ok"},{"op":"page-break"}]"#,
            r#"[{"op":"page","paper":"A4","margins_mm":[150,0,150,0]},{"op":"paragraph","text":"x"}]"#,
            r#"[{"op":"table","rows":[[1,2],[3]]}]"#,
            r#"[{"op":"paragraph","runs":[{"text":"x","style":{"size":0}}]}]"#,
            r#"[{"op":"heading","typo":"x"}]"#,
        ] {
            assert!(build(None, "docx", plan.as_bytes()).is_err(), "{plan}");
        }
    }
    #[test]
    fn unicode_spans_and_page_break() {
        let mut w = Writer {
            doc: Doc {
                paras: vec![],
                ..Default::default()
            },
            new_page: false,
            series: 0,
        };
        for op in serde_json::from_str::<Vec<Op>>(r#"[{"op":"paragraph","text":"Mañana ","runs":[{"text":"東京","style":{"bold":true}}]},{"op":"page-break"},{"op":"heading","text":"Fin"}]"#).unwrap(){w.apply(op).unwrap()}
        assert_eq!(w.doc.text, "Mañana 東京\nFin");
        assert!(w.doc.font("Mañana ".len() + 3).bold);
        assert!(w.doc.paras[1].page);
    }
}
