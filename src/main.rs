mod editor;
mod files;
mod input;
mod install;
mod layout;
mod model;
mod ribbon;
mod sample;
mod word;
use editor::{Editor, State};
use gtk::{
    self, ApplicationWindow, Box as Row, Button, DrawingArea, Label, Orientation::*,
    ScrolledWindow, gdk, gio, glib, prelude::*,
};
use model::*;
use std::{
    cell::{Cell, RefCell},
    fs,
    path::{Path, PathBuf},
    rc::Rc,
    time::Duration,
};
const ID: &str = "io.github.exo273.MeridianDocs";
const GAP: f64 = 24.;
thread_local! {static OPEN:RefCell<Vec<Rc<Ui>>>=const{RefCell::new(vec![])}}
fn data() -> PathBuf {
    glib::user_data_dir().join("meridian-docs")
}
struct Ui {
    win: ApplicationWindow,
    e: RefCell<Editor>,
    area: DrawingArea,
    scroll: ScrolledWindow,
    rail: Row,
    side: ScrolledWindow,
    title: Label,
    status: Label,
    hint: Label,
    zoom: gtk::Scale,
    zoom_btn: Button,
    tools: Row,
    path: RefCell<Option<PathBuf>>,
    original: Option<PathBuf>,
    backup: PathBuf,
    rev: Cell<u64>,
    blink: Cell<bool>,
    im: gtk::IMMulticontext,
}
fn label(text: &str, style: &str) -> Label {
    Label::builder()
        .label(text)
        .xalign(0.)
        .css_classes([style])
        .build()
}
fn button(u: &Rc<Ui>, text: &str, icon: &str, f: impl Fn(&Rc<Ui>) + 'static) -> Button {
    let b = if icon.is_empty() {
        Button::with_label(text)
    } else {
        Button::from_icon_name(icon)
    };
    b.set_tooltip_text(Some(text));
    b.add_css_class("flat");
    b.set_focus_on_click(false);
    let w = Rc::downgrade(u);
    b.connect_clicked(move |_| {
        if let Some(u) = w.upgrade() {
            f(&u)
        }
    });
    b
}
fn bar_scroll(b: &Row) -> ScrolledWindow {
    ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::External)
        .vscrollbar_policy(gtk::PolicyType::Never)
        .propagate_natural_height(true)
        .hexpand(true)
        .child(b)
        .build()
}
impl Ui {
    fn error(&self, msg: &str) {
        gtk::AlertDialog::builder()
            .message("Meridian Docs")
            .detail(msg)
            .build()
            .show(Some(&self.win))
    }
    fn scale(&self) -> f64 {
        self.zoom.value() / 75.
    }
    fn left(&self, w: f64) -> f64 {
        ((self.area.width() as f64 - w * self.scale()) / 2.).max(GAP)
    }
    fn change(self: &Rc<Self>, typing: bool, f: impl FnOnce(&mut State)) {
        self.e.borrow_mut().change(typing, f);
        self.rev.set(self.rev.get() + 1);
        self.sync(true)
    }
    fn go(self: &Rc<Self>, i: usize, extend: bool) {
        self.e.borrow_mut().go(i, extend);
        self.sync(false)
    }
    fn paint(&self, c: &gtk::cairo::Context, w: i32) {
        let e = self.e.borrow();
        let b = &e.book;
        let k = self.scale();
        let width = b.paper.w * k;
        let h = b.paper.h * k;
        let x = ((w as f64 - width) / 2.).max(GAP);
        let (_, top, _, bottom) = c.clip_extents().unwrap_or((0., 0., w as f64, 2000.));
        let sel = e.now.selection();
        let cursor =
            (self.blink.get() && self.area.has_focus() && sel.is_empty()).then_some(e.now.pos);
        for n in (top / (h + GAP)) as usize..b.len() {
            let y = GAP + n as f64 * (h + GAP);
            if y > bottom {
                break;
            }
            for a in 1..=5 {
                let a = a as f64;
                c.set_source_rgba(0., 0., 0., 0.035);
                c.rectangle(x - a, y - a + 2., width + 2. * a, h + 2. * a);
                let _ = c.fill();
            }
            let _ = c.save();
            c.translate(x, y);
            c.scale(k, k);
            b.paint(c, &e.now.doc, n, sel.clone(), cursor);
            let _ = c.restore();
        }
    }
    fn sync(self: &Rc<Self>, changed: bool) {
        let e = self.e.borrow();
        let b = &e.book;
        let page = e.page();
        let k = self.scale();
        let d = &e.now.doc;
        self.area
            .set_content_width((b.paper.w * k + 2. * GAP).ceil() as i32);
        self.area
            .set_content_height(((b.paper.h * k + GAP) * b.len() as f64 + GAP).ceil() as i32);
        self.title.set_text(&format!(
            "{}{}    ·    Meridian Docs",
            if e.dirty() { "●  " } else { "" },
            self.path
                .borrow()
                .as_ref()
                .or(self.original.as_ref())
                .and_then(|p| p.file_name())
                .and_then(|n| n.to_str())
                .unwrap_or("Sin título")
        ));
        self.status.set_text(&format!(
            "Página {} de {}    ·    {} palabras    ·    {}",
            page + 1,
            b.len(),
            d.words(),
            d.paper.name()
        ));
        self.zoom_btn
            .set_label(&format!("{:.0} %", self.zoom.value()));
        self.blink.set(true);
        self.area.queue_draw();
        let mut next = self.rail.first_child();
        for n in 0..b.len() {
            let row = if let Some(r) = next.take() {
                next = r.next_sibling();
                r
            } else {
                let a = DrawingArea::builder().content_width(132).build();
                let w = Rc::downgrade(self);
                a.set_draw_func(move |_, c, width, _| {
                    if let Some(u) = w.upgrade() {
                        let e = u.e.borrow();
                        if n < e.book.len() {
                            let k = width as f64 / e.book.paper.w;
                            c.scale(k, k);
                            e.book.paint(c, &e.now.doc, n, 0..0, None)
                        }
                    }
                });
                let b = button(self, &format!("Página {}", n + 1), "", move |u| {
                    let pos = u.e.borrow().book.start(n);
                    u.area.grab_focus();
                    u.go(pos, false);
                    let step = u.e.borrow().book.paper.h * u.scale() + GAP;
                    u.scroll.vadjustment().set_value(n as f64 * step)
                });
                let r = Row::new(Vertical, 4);
                r.append(&a);
                let no = Label::new(Some(&(n + 1).to_string()));
                no.add_css_class("caption");
                r.append(&no);
                b.set_child(Some(&r));
                b.add_css_class("thumb");
                self.rail.append(&b);
                b.upcast()
            };
            if n == page {
                row.add_css_class("active")
            } else {
                row.remove_css_class("active")
            }
            let a = row.first_child().unwrap().first_child().unwrap();
            a.set_size_request(132, (132. * b.paper.h / b.paper.w).round() as i32);
            if changed {
                a.queue_draw()
            }
        }
        while let Some(r) = next {
            next = r.next_sibling();
            self.rail.remove(&r)
        }
        self.update_format(&e);
        let line = &b.lines[b.index(e.now.pos)];
        let x = self.left(b.paper.w) + line.cx(e.now.pos) * k;
        let y = GAP + page as f64 * (b.paper.h * k + GAP) + line.y * k;
        self.im.set_cursor_location(&gdk::Rectangle::new(
            x as i32,
            y as i32,
            2,
            (line.h * k) as i32,
        ));
        let w = Rc::downgrade(self);
        let lh = line.h * k;
        glib::idle_add_local_once(move || {
            if let Some(u) = w.upgrade() {
                for (adj, a, z) in [
                    (u.scroll.vadjustment(), y - 20., y + lh + 24.),
                    (u.scroll.hadjustment(), x - 24., x + 24.),
                ] {
                    if adj.page_size() > 0. {
                        adj.clamp_page(a, z)
                    }
                }
            }
        });
    }
}
