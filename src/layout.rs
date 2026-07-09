use crate::model::*;
use gtk::{
    cairo,
    pango::{self as p, Layout},
};
use pangocairo::functions as pc;
use std::{io::Cursor, ops::Range};
const S: f64 = p::SCALE as f64;
fn unit(v: i32) -> f64 {
    v as f64 / S
}
fn desc(f: &Font) -> p::FontDescription {
    let mut d = p::FontDescription::new();
    d.set_family(&f.family);
    d.set_absolute_size(f.size * S);
    if f.bold {
        d.set_weight(p::Weight::Bold)
    }
    if f.italic {
        d.set_style(p::Style::Italic)
    }
    d
}
fn rgb(n: u32) -> (u16, u16, u16) {
    let v = |i: u32| (((n >> i) & 255) * 257) as u16;
    (v(16), v(8), v(0))
}
fn typeset(ctx: &p::Context, d: &Doc, r: Range<usize>, para: &Para, w: f64) -> Layout {
    let l = Layout::new(ctx);
    l.set_text(&d.text[r.clone()]);
    l.set_width((w.max(10.) * S) as i32);
    l.set_wrap(p::WrapMode::WordChar);
    l.set_indent((para.first.clamp(-w * 0.5, w * 0.8) * S) as i32);
    l.set_alignment(match para.align {
        1 => p::Alignment::Center,
        2 => p::Alignment::Right,
        _ => p::Alignment::Left,
    });
    l.set_justify(para.align == 3);
    l.set_font_description(Some(&desc(&para.font)));
    let attrs = p::AttrList::new();
    for (range, f) in d.runs(r.clone()) {
        let add = |mut a: p::Attribute| {
            a.set_start_index((range.start - r.start) as u32);
            a.set_end_index((range.end - r.start) as u32);
            attrs.insert(a)
        };
        add(p::AttrFontDesc::new(&desc(f)).into());
        let (a, b, c) = rgb(f.ink);
        add(p::AttrColor::new_foreground(a, b, c).into());
        if let Some(n) = f.mark {
            let (a, b, c) = rgb(n);
            add(p::AttrColor::new_background(a, b, c).into())
        }
        if f.underline {
            add(p::AttrInt::new_underline(p::Underline::Single).into())
        }
        if f.strike {
            add(p::AttrInt::new_strikethrough(true).into())
        }
    }
    l.set_attributes(Some(&attrs));
    l
}
pub struct Line {
    pub page: usize,
    pub x: f64,
    pub y: f64,
    pub h: f64,
    pub start: usize,
    pub end: usize,
    baseline: f64,
    base: usize,
    line: p::LayoutLine,
    _layout: Layout,
}
impl Line {
    pub fn cx(&self, pos: usize) -> f64 {
        self.x
            + unit(
                self.line
                    .index_to_x((pos.clamp(self.start, self.end) - self.base) as i32, false),
            )
    }
    pub fn at(&self, x: f64) -> usize {
        let hit = self.line.x_to_index(((x - self.x) * S) as i32);
        let i = hit.index().max(0) as usize;
        let t = self._layout.text();
        let extra = t
            .get(i..)
            .unwrap_or("")
            .chars()
            .take(hit.trailing() as usize)
            .map(char::len_utf8)
            .sum::<usize>();
        (self.base + i + extra).clamp(self.start, self.end)
    }
}
enum Art {
    Mark(String, f64, f64, f64),
    Cell(f64, f64, f64, f64, bool),
    Picture(cairo::ImageSurface, f64, f64, f64, f64),
}
#[derive(Default)]
struct Page {
    lines: Vec<usize>,
    art: Vec<Art>,
}
pub struct Book {
    pub lines: Vec<Line>,
    pages: Vec<Page>,
    pub paper: Paper,
}
fn context() -> p::Context {
    let ctx = pc::create_context(
        &cairo::Context::new(cairo::ImageSurface::create(cairo::Format::ARgb32, 1, 1).unwrap())
            .unwrap(),
    );
    ctx.set_round_glyph_positions(false);
    let mut opts = cairo::FontOptions::new().unwrap();
    opts.set_hint_metrics(cairo::HintMetrics::Off);
    pc::context_set_font_options(&ctx, Some(&opts));
    ctx
}
fn label(c: &cairo::Context, t: &str, x: f64, y: f64, w: f64, size: f64, right: bool) {
    let l = pc::create_layout(c);
    l.set_text(t);
    l.set_width((w * S) as i32);
    l.set_single_paragraph_mode(true);
    l.set_ellipsize(p::EllipsizeMode::End);
    if right {
        l.set_alignment(p::Alignment::Right)
    }
    l.set_font_description(Some(&desc(&Font {
        size,
        family: "Sans".into(),
        ..Font::default()
    })));
    c.move_to(x, y);
    pc::show_layout(c, &l)
}
impl Book {
    fn page(&mut self) {
        self.pages.push(Page::default())
    }
    fn art(&mut self, a: Art) {
        self.pages.last_mut().unwrap().art.push(a)
    }
    pub fn len(&self) -> usize {
        self.pages.len()
    }
    pub fn start(&self, page: usize) -> usize {
        self.pages[page]
            .lines
            .first()
            .map(|&i| &self.lines[i])
            .map_or(0, |l| l.start)
    }
    pub fn index(&self, pos: usize) -> usize {
        self.lines
            .partition_point(|l| l.start <= pos)
            .saturating_sub(1)
    }
    pub fn hit(&self, n: usize, x: f64, y: f64) -> usize {
        let page = &self.pages[n.min(self.len() - 1)];
        page.lines
            .iter()
            .map(|&i| &self.lines[i])
            .min_by(|a, b| {
                let dist = |l: &Line| {
                    let dx = l.cx(l.at(x)) - x;
                    let dy = y - y.clamp(l.y, l.y + l.h);
                    dx * dx + dy * dy * 100.
                };
                dist(a).total_cmp(&dist(b))
            })
            .map_or(self.start(n), |l| l.at(x))
    }
}
