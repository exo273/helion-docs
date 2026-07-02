use crate::{layout::Book, model::*};
use std::{ops::Range, rc::Rc, time::Instant};
#[derive(Clone, Default)]
pub struct State {
    pub doc: Rc<Doc>,
    pub pos: usize,
    pub anchor: usize,
    pub pending: Option<Font>,
}
impl State {
    pub fn selection(&self) -> Range<usize> {
        self.anchor.min(self.pos)..self.anchor.max(self.pos)
    }
    pub fn go(&mut self, i: usize, extend: bool) {
        self.pos = i;
        if !extend {
            self.anchor = i
        }
        self.pending = None
    }
    pub fn font(&self) -> Font {
        self.pending
            .clone()
            .unwrap_or_else(|| self.doc.font(self.pos))
    }
    pub fn doc(&mut self) -> &mut Doc {
        Rc::make_mut(&mut self.doc)
    }
    pub fn replace(&mut self, s: &str) {
        let r = self.selection();
        let f = self.font();
        let end = r.start + s.len();
        let d = self.doc();
        d.replace(r, s, &f);
        self.go(end, false);
        if !s.ends_with('\n') {
            self.pending = Some(f)
        }
    }
    pub fn paste(&mut self, source: &State) {
        let r = source.selection();
        let dest = self.selection().start;
        let src = &source.doc;
        let whole = self.doc.paragraph(dest).is_empty();
        self.replace(&src.text[r.clone()]);
        let base = self.doc.index(dest);
        let d = self.doc();
        d.copy_runs(dest, src, r.clone());
        let a = src.index(r.start);
        let b = src.index(r.end);
        for (i, p) in src.paras[a..=b].iter().enumerate() {
            if i > 0 || whole {
                d.paras[base + i] = p.clone()
            }
        }
        self.pending = None;
    }
    pub fn enter(&mut self, page: bool) {
        let i = self.doc.index(self.pos);
        if !page && self.doc.paras[i].list != 0 && self.doc.paragraph(self.pos).is_empty() {
            self.doc().paras[i].list = 0;
            return;
        }
        self.replace("\n");
        let i = self.doc.index(self.pos);
        let p = &mut self.doc().paras[i];
        p.page = page;
        p.table = false;
    }
    pub fn format(&mut self, edit: impl Fn(&mut Font)) {
        let r = self.selection();
        if r.is_empty() {
            let mut f = self.font();
            edit(&mut f);
            self.pending = Some(f)
        } else {
            self.doc().format(r, edit)
        }
    }
    pub fn paras(&mut self, edit: impl Fn(&mut Para)) {
        let r = self.selection();
        let a = self.doc.index(r.start);
        let b = self.doc.index(if r.is_empty() {
            r.end
        } else {
            self.doc.prev(r.end)
        });
        for p in &mut self.doc().paras[a..=b] {
            edit(p)
        }
    }
    pub fn style(&mut self, level: u8) {
        let r = self.selection();
        let start = self.doc.paragraph(r.start).start;
        let end = self
            .doc
            .paragraph(if r.is_empty() {
                r.end
            } else {
                self.doc.prev(r.end)
            })
            .end;
        let mut f = Font::default();
        if level > 0 {
            f.family = "Liberation Sans".into();
            f.size = match level {
                1 => 25.,
                2 => 18.,
                _ => 14.,
            };
            f.bold = true;
            f.ink = if level == 1 { 0x163766 } else { 0x215abd }
        }
        self.paras(|p| {
            p.level = level;
            p.font = f.clone();
            p.before = if level == 0 { 0. } else { 8. };
            p.after = 8.
        });
        self.doc().format(start..end, |s| *s = f.clone());
        self.pending = Some(f)
    }
    pub fn block(&mut self, text: &str, edit: impl Fn(&mut Para)) {
        let r = self.selection();
        let add = r.start != self.doc.paragraph(r.start).start;
        let start = r.start + add as usize;
        let s = format!("{}{text}\n", if add { "\n" } else { "" });
        self.replace(&s);
        let a = self.doc.index(start);
        let n = text.matches('\n').count() + 1;
        for p in &mut self.doc().paras[a..a + n] {
            *p = Para::default();
            edit(p)
        }
        self.go(start, false)
    }
}
