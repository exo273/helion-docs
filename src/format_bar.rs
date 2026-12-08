// Shared ribbon conventions for Meridian Docs and Slides.
use super::*;
use gtk::cairo::Context;

#[derive(Clone)]
pub struct Paint {
    value: Rc<Cell<u32>>,
    icon: Rc<RefCell<glib::WeakRef<DrawingArea>>>,
}
impl Paint {
    fn new(rgb: u32) -> Self {
        Self {
            value: Rc::new(Cell::new(rgb)),
            icon: Default::default(),
        }
    }
    pub fn set(&self, rgb: u32) {
        self.value.set(rgb);
        if let Some(area) = self.icon.borrow().upgrade() {
            area.queue_draw();
        }
    }
}
pub struct Palette {
    ink: Paint,
    mark: Paint,
    fill: Paint,
}
impl Default for Palette {
    fn default() -> Self {
        Self {
            ink: Paint::new(0xd92931),
            mark: Paint::new(0xffed42),
            fill: Paint::new(0x4472c4),
        }
    }
}
impl Palette {
    pub fn paint(&self, key: &str) -> &Paint {
        match key {
            "Resaltado" => &self.mark,
            "Relleno" => &self.fill,
            _ => &self.ink,
        }
    }
}
impl Ui {
    pub fn custom_paint(self: &Rc<Self>, key: &'static str) {
        let rgb = self.palette.paint(key).value.get();
        let channel = |shift: u32| ((rgb >> shift) & 255) as f32 / 255.;
        let initial = gdk::RGBA::new(channel(16), channel(8), channel(0), 1.);
        let dialog = gtk::ColorDialog::builder()
            .title(tr(key))
            .with_alpha(false)
            .build();
        let weak = Rc::downgrade(self);
        dialog.choose_rgba(
            Some(&self.win),
            Some(&initial),
            gio::Cancellable::NONE,
            move |v| {
                if let (Ok(v), Some(u)) = (v, weak.upgrade()) {
                    let n = |v: f32| (v * 255.).round() as u32;
                    u.apply_paint(
                        key,
                        Some(n(v.red()) << 16 | n(v.green()) << 8 | n(v.blue())),
                    );
                }
            },
        );
    }
}
fn source(c: &Context, rgb: u32) {
    let channel = |shift: u32| f64::from((rgb >> shift) & 255) / 255.;
    c.set_source_rgb(channel(16), channel(8), channel(0));
}
fn line(c: &Context, pts: &[(f64, f64)]) {
    c.move_to(pts[0].0, pts[0].1);
    for &(x, y) in &pts[1..] {
        c.line_to(x, y);
    }
    let _ = c.stroke();
}
