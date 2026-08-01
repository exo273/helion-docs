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
    for (&at, im) in d.images.range(r.clone()) {
        let k = (w.max(1.) / im.w)
            .min((d.paper.h - d.paper.margins[1] - d.paper.margins[3] - 24.) / para.line / im.h)
            .min(1.);
        let h = (im.h * k * S) as i32;
        let rect = p::Rectangle::new(0, -h, (im.w * k * S) as i32, h);
        let mut a: p::Attribute = p::AttrShape::new(&rect, &rect).into();
        a.set_start_index((at - r.start) as u32);
        a.set_end_index((at - r.start + 3) as u32);
        attrs.insert(a);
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
    pub fn vertical(&self, d: &Doc, j: usize, x: f64) -> usize {
        let line = &self.lines[j];
        let pos = line.at(x);
        if pos > line.start && self.lines.get(j + 1).is_some_and(|next| next.start == pos) {
            d.prev(pos)
        } else {
            pos
        }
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
    pub fn new(d: &Doc) -> Self {
        let ctx = context();
        let mut b = Self {
            paper: d.paper.clone(),
            lines: vec![],
            pages: vec![],
        };
        b.page();
        let [left, top, right, bottom] = d.paper.margins;
        let width = d.paper.w - left - right;
        let limit = d.paper.h - bottom;
        let mut y = top;
        let mut offset = 0;
        let mut count = 0;
        for (i, (para, text)) in d.paras.iter().zip(d.text.split('\n')).enumerate() {
            if para.page && i > 0 {
                b.page();
                y = top
            }
            if y > top {
                y += para.before
            }
            let indent = para.indent.clamp(0., width - 36.) + if para.list > 0 { 18. } else { 0. };
            let mut cols = vec![];
            let mut start = offset;
            let cells: Vec<_> = if para.table {
                text.split('\t').collect()
            } else {
                vec![text]
            };
            let cw = (width - indent) / cells.len() as f64;
            let pad = if para.table { 5. } else { 0. };
            let mut max_h: f64 = 0.;
            for cell in cells {
                let l = typeset(&ctx, d, start..start + cell.len(), para, cw - 2. * pad);
                let mut it = l.iter();
                let mut col = vec![];
                let mut height = 0.;
                loop {
                    let line = it.line_readonly().unwrap();
                    let rect = it.line_extents().1;
                    let h = unit(rect.height()).max(1.) * para.line;
                    let a = start + line.start_index() as usize;
                    col.push(Line {
                        page: 0,
                        x: left + indent + cols.len() as f64 * cw + pad + unit(rect.x()),
                        y: 0.,
                        h,
                        start: a,
                        end: a + line.length() as usize,
                        baseline: unit(it.baseline() - rect.y()),
                        base: start,
                        line,
                        _layout: l.clone(),
                    });
                    height += h;
                    if !it.next_line() {
                        break;
                    }
                }
                max_h = max_h.max(height);
                cols.push(col);
                start += cell.len() + 1;
            }
            let row_h = max_h + 2. * pad;
            let min = if para.table {
                row_h
            } else {
                cols[0][0].h + if para.level > 0 { 24. } else { 0. }
            };
            if y + min > limit && y > top {
                b.page();
                y = top
            }
            if para.list == 2 {
                count += 1
            } else {
                count = 0
            }
            if para.list != 0 {
                b.art(Art::Mark(
                    if para.list == 1 {
                        "•".to_string()
                    } else {
                        format!("{count}.")
                    },
                    left + indent - 20.,
                    y,
                    para.font.size,
                ))
            }
            if para.table {
                // Keep text offsets ordered by cell, even when one row spans sheets.
                let first_page = b.len() - 1;
                let mut heights = vec![0.0f64];
                for col in cols.iter_mut() {
                    let mut segment = 0;
                    let mut yy = y + pad;
                    for line in col {
                        if yy + line.h + pad > limit && yy > top + pad {
                            segment += 1;
                            yy = top + pad;
                            if segment == heights.len() {
                                heights.push(0.)
                            }
                        }
                        line.page = first_page + segment;
                        line.y = yy;
                        yy += line.h;
                        heights[segment] = heights[segment].max(yy + pad);
                    }
                }
                for (segment, bottom) in heights.into_iter().enumerate() {
                    if segment > 0 {
                        b.page();
                        y = top
                    }
                    for j in 0..cols.len() {
                        b.art(Art::Cell(
                            left + indent + j as f64 * cw,
                            y,
                            cw,
                            bottom - y,
                            i == 0 || !d.paras[i - 1].table,
                        ));
                    }
                    y = bottom;
                }
                for line in cols.into_iter().flatten() {
                    b.pages[line.page].lines.push(b.lines.len());
                    b.lines.push(line);
                }
            } else {
                for mut line in cols.into_iter().flatten() {
                    if y + line.h > limit && y > top {
                        b.page();
                        y = top
                    }
                    line.page = b.len() - 1;
                    line.y = y;
                    y += line.h;
                    b.pages[line.page].lines.push(b.lines.len());
                    b.lines.push(line);
                }
                y += para.after;
            }
            offset += text.len() + 1;
        }
        for l in &b.lines {
            for (&at, im) in d.images.range(l.start..l.end) {
                if let Ok(pic) = cairo::ImageSurface::create_from_png(&mut Cursor::new(&*im.png)) {
                    let rect = l._layout.index_to_pos((at - l.base) as i32);
                    let w = unit(rect.width()).abs();
                    let h = w * im.h / im.w;
                    b.pages[l.page].art.push(Art::Picture(
                        pic,
                        l.cx(at).min(l.cx(at + 3)),
                        l.y + l.baseline - h,
                        w,
                        h,
                    ));
                }
            }
        }
        b
    }
    pub fn paint(
        &self,
        c: &cairo::Context,
        d: &Doc,
        n: usize,
        sel: Range<usize>,
        cursor: Option<usize>,
    ) {
        let p = &self.paper;
        let [left, top, right, bot] = p.margins;
        let _ = c.save();
        c.rectangle(0., 0., p.w, p.h);
        c.clip();
        c.set_source_rgb(1., 1., 1.);
        let _ = c.paint();
        let w = p.w - left - right;
        c.set_source_rgb(0.26, 0.31, 0.4);
        if !d.header.is_empty() {
            label(c, &d.header, left, (top - 11.) / 2., w, 9., false)
        }
        let fy = p.h - (bot + 11.) / 2.;
        if !d.footer.is_empty() {
            label(c, &d.footer, left, fy, w - 36., 9., false)
        }
        if d.number {
            label(c, &(n + 1).to_string(), left, fy, w, 9., true)
        }
        for art in &self.pages[n].art {
            match art {
                Art::Cell(x, y, w, h, first) => {
                    c.rectangle(*x, *y, *w, *h);
                    if *first {
                        c.set_source_rgb(0.90, 0.94, 1.);
                        let _ = c.fill_preserve();
                    }
                    c.set_source_rgb(0.59, 0.67, 0.79);
                    c.set_line_width(0.55);
                    let _ = c.stroke();
                }
                Art::Mark(t, x, y, s) => {
                    c.set_source_rgb(0.1, 0.1, 0.1);
                    label(c, t, *x, *y, 20., *s, false)
                }
                Art::Picture(pic, x, y, w, h) => {
                    let _ = c.save();
                    c.translate(*x, *y);
                    c.scale(*w / pic.width() as f64, *h / pic.height() as f64);
                    let _ = c.set_source_surface(pic, 0., 0.);
                    let _ = c.paint();
                    let _ = c.restore();
                }
            }
        }
        for &idx in &self.pages[n].lines {
            let l = &self.lines[idx];
            c.set_source_rgb(0., 0., 0.);
            c.move_to(l.x, l.y + l.baseline);
            pc::show_layout_line(c, &l.line);
            if sel.start < l.end && sel.end > l.start {
                c.set_source_rgba(0.16, 0.44, 0.97, 0.25);
                for pair in l
                    .line
                    .x_ranges(
                        (sel.start.max(l.start) - l.base) as i32,
                        (sel.end.min(l.end) - l.base) as i32,
                    )
                    .as_chunks::<2>()
                    .0
                {
                    c.rectangle(l.x + unit(pair[0]), l.y, unit(pair[1] - pair[0]), l.h);
                    let _ = c.fill();
                }
            }
            if let Some(pos) = cursor
                && self.index(pos) == idx
            {
                c.set_source_rgb(0.1, 0.32, 0.88);
                c.rectangle(l.cx(pos), l.y, 1.1, l.h);
                let _ = c.fill();
            }
        }
        let _ = c.restore();
    }
    pub fn pdf(&self, d: &Doc) -> Result<Vec<u8>> {
        let surface = cairo::PdfSurface::for_stream(self.paper.w, self.paper.h, Vec::<u8>::new())
            .map_err(|e| e.to_string())?;
        let c = cairo::Context::new(&surface).map_err(|e| e.to_string())?;
        for n in 0..self.len() {
            self.paint(&c, d, n, 0..0, None);
            c.show_page().map_err(|e| e.to_string())?
        }
        drop(c);
        Ok(*surface
            .finish_output_stream()
            .map_err(|e| e.to_string())?
            .downcast::<Vec<u8>>()
            .unwrap())
    }
}
