use super::*;
use gtk::cairo::{self, Context};
use std::f64::consts::TAU;
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Flow {
    #[default]
    Inline,
    Left,
    Right,
    Block,
}
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Source {
    pub kind: String,
    pub text: String,
    pub color: u32,
}
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub at: usize,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}
impl Frame {
    pub fn drag_scale(self, corner: usize, dx: f64, dy: f64) -> f64 {
        let x = if corner % 2 == 0 { -dx } else { dx };
        let y = if corner < 2 { -dy } else { dy };
        (1. + (x * self.w + y * self.h) / (self.w * self.w + self.h * self.h).max(0.01)).max(0.05)
    }

    pub fn corners(self) -> [(f64, f64); 4] {
        [
            (self.x, self.y),
            (self.x + self.w, self.y),
            (self.x, self.y + self.h),
            (self.x + self.w, self.y + self.h),
        ]
    }
}
impl Doc {
    pub fn object_flow(&self, at: usize) -> Flow {
        let mode = self.images[&at].flow;
        if mode == Flow::Inline
            || self.paras[self.index(at)].table.is_some()
            || self
                .images
                .range(self.paragraph(at).start..at)
                .any(|(_, v)| v.flow != Flow::Inline)
        {
            Flow::Inline
        } else {
            mode
        }
    }
}
impl Image {
    pub fn fit(&self, width: f64, height: f64, flow: Flow) -> (f64, f64) {
        let available = if matches!(flow, Flow::Left | Flow::Right) {
            width * 0.62
        } else {
            width
        };
        let k = (available.max(1.) / self.w)
            .min(height.max(1.) / self.h)
            .min(1.);
        (self.w * k, self.h * k)
    }
    pub fn resize(&mut self, w: f64) {
        let ratio = self.h / self.w;
        self.w = w.clamp(1., (4000. / ratio).clamp(1., 4000.));
        self.h = self.w * ratio;
    }
}
const CHARTS: [(&str, &str); 4] = [
    ("bars", "Columnas"),
    ("lineChart", "Líneas"),
    ("pie", "Circular"),
    ("ring", "Anillo"),
];
fn rgb(n: u32) -> (f64, f64, f64) {
    let f = |i: u32| ((n >> i) & 255) as f64 / 255.;
    (f(16), f(8), f(0))
}
fn color(c: &Context, n: u32) {
    let (r, g, b) = rgb(n);
    c.set_source_rgb(r, g, b)
}
impl Source {
    pub fn sample(kind: &str) -> Self {
        let text = if kind == "text" {
            "Escribe aquí"
        } else if shapes::lookup(kind).is_some() {
            ""
        } else {
            "24 48 36 72"
        };
        Self {
            kind: kind.into(),
            text: text.into(),
            color: 0x3269cc,
        }
    }
}
