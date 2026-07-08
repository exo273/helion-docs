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
}
