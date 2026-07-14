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
