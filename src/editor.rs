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
    pub fn section(&self) -> &Section {
        self.doc.section(self.doc.index(self.pos))
    }
    pub fn section_mut(&mut self) -> &mut Section {
        let i = self.doc.section_index(self.doc.index(self.pos));
        let d = self.doc();
        d.paras[i].section.as_deref_mut().unwrap_or(&mut d.initial)
    }
    pub fn split_section(&mut self, continuous: bool) {
        self.go(self.selection().start, false);
        let mut sec = self.section().clone();
        sec.continuous = continuous;
        sec.restart = None;
        let start = self.selection().start;
        if start == 0 || self.doc.paragraph(start).start != start {
            self.enter(true);
        }
        let i = self.doc.index(self.pos);
        let p = &mut self.doc().paras[i];
        p.page = false;
        p.section = Some(Box::new(sec));
    }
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
                let section = d.paras[base + i].section.take();
                d.paras[base + i] = p.clone();
                if i == 0 {
                    d.paras[base + i].section = section;
                }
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
            p.keep_next = level > 0;
            p.font = f.clone();
            p.before = if level == 0 { 0. } else { 8. };
            p.after = 8.
        });
        self.doc().format(start..end, |s| {
            let link = s.link.take();
            *s = f.clone();
            s.link = link
        });
        self.pending = Some(f)
    }
    pub fn insert_image(&mut self, im: Image) {
        self.block("\u{fffc}", |p| p.align = 1);
        let at = self.pos;
        self.doc().images.insert(at, im);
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
            *p = Para {
                section: p.section.take(),
                ..Default::default()
            };
            edit(p)
        }
        self.go(start, false)
    }
}
pub struct Editor {
    pub now: State,
    pub book: Book,
    undo: Vec<State>,
    redo: Vec<State>,
    last: Option<Instant>,
    pub saved: Rc<Doc>,
}
impl Editor {
    pub fn new(d: Doc) -> Self {
        let book = Book::new(&d);
        let saved = Rc::new(d);
        Self {
            now: State {
                doc: saved.clone(),
                ..State::default()
            },
            saved,
            book,
            undo: vec![],
            redo: vec![],
            last: None,
        }
    }
    pub fn dirty(&self) -> bool {
        !Rc::ptr_eq(&self.saved, &self.now.doc) && self.saved != self.now.doc
    }
    pub fn change(&mut self, typing: bool, f: impl FnOnce(&mut State)) {
        let old = self.now.clone();
        f(&mut self.now);
        if Rc::ptr_eq(&old.doc, &self.now.doc) {
            self.last = None;
            return;
        }
        if !typing || self.last.is_none_or(|t| t.elapsed().as_millis() > 800) {
            if self.undo.len() >= 80 {
                self.undo.remove(0);
            }
            self.undo.push(old)
        }
        self.redo.clear();
        self.last = typing.then(Instant::now);
        self.book = Book::new(&self.now.doc);
    }
    pub fn history(&mut self, redo: bool) {
        let (a, b) = if redo {
            (&mut self.redo, &mut self.undo)
        } else {
            (&mut self.undo, &mut self.redo)
        };
        if let Some(s) = a.pop() {
            b.push(std::mem::replace(&mut self.now, s));
            self.last = None;
            self.book = Book::new(&self.now.doc)
        }
    }
    pub fn go(&mut self, i: usize, extend: bool) {
        self.last = None;
        self.now.go(i, extend)
    }
    pub fn page(&self) -> usize {
        self.book.lines[self.book.index(self.now.pos)].page
    }
}
