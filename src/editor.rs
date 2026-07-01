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
}
