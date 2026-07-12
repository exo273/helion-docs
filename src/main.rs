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
}
