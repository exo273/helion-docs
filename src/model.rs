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
    pub image: Option<Image>,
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
            image: None,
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
}
