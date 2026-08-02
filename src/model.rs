use std::{ops::Range, sync::Arc};
use unicode_segmentation::UnicodeSegmentation;
pub type Result<T> = std::result::Result<T, String>;
pub const PAPERS: &[(&str, f64, f64)] = &[
    ("A4", 210., 297.),
    ("Carta · Letter", 215.9, 279.4),
    ("Legal", 215.9, 355.6),
    ("Oficio", 215.9, 330.2),
    ("A3", 297., 420.),
    ("A5", 148., 210.),
    ("B5", 176., 250.),
    ("Tabloide", 279.4, 431.8),
    ("Ejecutivo", 184.15, 266.7),
];
pub fn pt(mm: f64) -> f64 {
    mm * 72. / 25.4
}
pub fn mm(points: f64) -> f64 {
    points * 25.4 / 72.
}
#[derive(Debug, Clone, PartialEq)]
pub struct Paper {
    pub w: f64,
    pub h: f64,
    pub margins: [f64; 4],
}
impl Default for Paper {
    fn default() -> Self {
        Self {
            w: pt(210.),
            h: pt(297.),
            margins: [72.; 4],
        }
    }
}
impl Paper {
    pub fn name(&self) -> &'static str {
        PAPERS
            .iter()
            .find(|(_, w, h)| {
                (self.w.min(self.h) - pt(*w)).abs() < 0.5
                    && (self.w.max(self.h) - pt(*h)).abs() < 0.5
            })
            .map_or("Personalizado", |x| x.0)
    }
    pub fn valid(&self) -> bool {
        let [l, t, r, b] = self.margins;
        (120.0..=2000.).contains(&self.w)
            && (120.0..=2000.).contains(&self.h)
            && l + r + 48. < self.w
            && t + b + 48. < self.h
            && self.margins.iter().all(|m| *m >= 0.)
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Font {
    pub family: String,
    pub size: f64,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strike: bool,
    pub ink: u32,
    pub link: Option<String>,
    pub mark: Option<u32>,
}
impl Default for Font {
    fn default() -> Self {
        Self {
            family: "Liberation Serif".into(),
            size: 12.,
            bold: false,
            italic: false,
            underline: false,
            strike: false,
            ink: 0x16191f,
            link: None,
            mark: None,
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Image {
    pub png: Arc<Vec<u8>>,
    pub w: f64,
    pub h: f64,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Para {
    pub align: u8,
    pub list: u8,
    pub indent: f64,
    pub first: f64,
    pub line: f64,
    pub before: f64,
    pub after: f64,
    pub page: bool,
    pub level: u8,
    pub table: bool,

    pub font: Font,
}
impl Default for Para {
    fn default() -> Self {
        Self {
            align: 0,
            list: 0,
            indent: 0.,
            first: 0.,
            line: 1.15,
            before: 0.,
            after: 6.,
            page: false,
            level: 0,
            table: false,

            font: Font::default(),
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct Span {
    pub range: Range<usize>,
    pub style: Font,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Doc {
    pub images: std::collections::BTreeMap<usize, Image>,
    pub language: String,
    pub warnings: Vec<String>,
    pub text: String,
    pub paras: Vec<Para>,
    pub spans: Vec<Span>,
    pub paper: Paper,
    pub header: String,
    pub footer: String,
    pub number: bool,
}
impl Default for Doc {
    fn default() -> Self {
        Self {
            images: Default::default(),
            language: "es-ES".into(),
            warnings: vec![],
            text: String::new(),
            paras: vec![Para::default()],
            spans: vec![],
            paper: Paper::default(),
            header: String::new(),
            footer: String::new(),
            number: false,
        }
    }
}
fn push(out: &mut Vec<Span>, range: Range<usize>, style: &Font) {
    if range.is_empty() {
        return;
    }
    if let Some(s) = out.last_mut()
        && s.range.end == range.start
        && &s.style == style
    {
        s.range.end = range.end
    } else {
        out.push(Span {
            range,
            style: style.clone(),
        })
    }
}
impl Doc {
    pub fn index(&self, i: usize) -> usize {
        self.text[..i].bytes().filter(|b| *b == 10).count()
    }
    pub fn paragraph(&self, i: usize) -> Range<usize> {
        self.text[..i].rfind('\n').map_or(0, |v| v + 1)
            ..self.text[i..].find('\n').map_or(self.text.len(), |v| v + i)
    }
    pub fn prev(&self, i: usize) -> usize {
        self.text[..i]
            .grapheme_indices(true)
            .next_back()
            .map_or(0, |p| p.0)
    }
    pub fn next(&self, i: usize) -> usize {
        i + self.text[i..].graphemes(true).next().map_or(0, str::len)
    }
    pub fn font(&self, i: usize) -> Font {
        let pos = if i > 0 && self.text.as_bytes()[i - 1] != 10 {
            i - 1
        } else {
            i
        };
        if self.text.as_bytes().get(pos).is_none_or(|c| *c == 10) {
            return self.paras[self.index(i)].font.clone();
        }
        self.spans
            .get(self.spans.partition_point(|s| s.range.end <= pos))
            .map(|r| r.style.clone())
            .unwrap_or_default()
    }
    pub fn runs(&self, r: Range<usize>) -> impl Iterator<Item = (Range<usize>, &Font)> {
        self.spans[self.spans.partition_point(|s| s.range.end <= r.start)..]
            .iter()
            .take_while(move |s| s.range.start < r.end)
            .map(move |s| (r.start.max(s.range.start)..r.end.min(s.range.end), &s.style))
    }
    pub fn format(&mut self, r: Range<usize>, edit: impl Fn(&mut Font)) {
        let mut out = vec![];
        for s in &self.spans {
            let a = s.range.start;
            let b = s.range.end;
            push(&mut out, a..b.min(r.start), &s.style);
            if a < r.end && b > r.start {
                let mut f = s.style.clone();
                edit(&mut f);
                push(&mut out, a.max(r.start)..b.min(r.end), &f)
            }
            push(&mut out, a.max(r.end)..b, &s.style)
        }
        self.spans = out
    }
    pub fn replace(&mut self, r: Range<usize>, text: &str, font: &Font) {
        let p = self.index(r.start);
        let q = self.index(r.end);
        let mut next = self.paras[p].clone();
        next.page = false;

        next.font = font.clone();
        if next.level > 0 {
            next = Para::default()
        }
        let count = text.matches('\n').count();
        if r.start == self.paragraph(r.start).start && q > p && r.end == self.paragraph(r.end).start
        {
            self.paras[p] = self.paras[q].clone();
        }
        self.paras
            .splice(p + 1..q + 1, std::iter::repeat_n(next, count));
        let mut out = Vec::with_capacity(self.spans.len() + 2);
        for s in &self.spans {
            push(&mut out, s.range.start..s.range.end.min(r.start), &s.style)
        }
        push(&mut out, r.start..r.start + text.len(), font);
        for s in &self.spans {
            if s.range.end > r.end {
                push(
                    &mut out,
                    s.range.start.max(r.end) - r.len() + text.len()
                        ..s.range.end - r.len() + text.len(),
                    &s.style,
                )
            }
        }
        self.spans = out;
        // Image anchors are byte positions of object replacement characters.
        let tail = self.images.split_off(&r.end);
        self.images.split_off(&r.start);
        self.images.extend(
            tail.into_iter()
                .map(|(at, im)| (at - r.len() + text.len(), im)),
        );
        self.text.replace_range(r.clone(), text);
        let mut lines = self.text[self.paragraph(r.start).start..].split('\n');
        for para in &mut self.paras[p..=p + count] {
            let line = lines.next().unwrap_or("");
            if line.is_empty() {
                para.font = font.clone()
            }
        }
    }
    pub fn copy_runs(&mut self, at: usize, src: &Doc, r: Range<usize>) {
        let mut out = vec![];
        for s in &self.spans {
            push(&mut out, s.range.start..s.range.end.min(at), &s.style)
        }
        self.images.extend(
            src.images
                .range(r.clone())
                .map(|(&pos, im)| (at + pos - r.start, im.clone())),
        );
        for (range, f) in src.runs(r.clone()) {
            push(
                &mut out,
                at + range.start - r.start..at + range.end - r.start,
                f,
            )
        }
        for s in &self.spans {
            push(
                &mut out,
                s.range.start.max(at + r.len())..s.range.end,
                &s.style,
            )
        }
        self.spans = out;
    }
    pub fn append(&mut self, s: &str, f: &Font) {
        let a = self.text.len();
        self.text.push_str(s);
        push(&mut self.spans, a..self.text.len(), f)
    }
    pub fn words(&self) -> usize {
        self.text.unicode_words().count()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unicode_edit() {
        let mut d = Doc::default();
        let f = Font::default();
        d.replace(0..0, "Día\n🖋️", &f);
        d.format(0..4, |s| s.bold = true);
        assert_eq!(d.prev(d.text.len()), 5);
        d.replace(4..5, " ", &f);
        assert_eq!(d.paras.len(), 1);
        assert!(d.font(3).bold);
        assert!(!d.font(5).bold);
        assert_eq!(d.text, "Día 🖋️")
    }
}
