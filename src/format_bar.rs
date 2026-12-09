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
fn glyph(key: &'static str, paint: Option<Paint>) -> DrawingArea {
    let area = DrawingArea::builder()
        .content_width(20)
        .content_height(20)
        .build();
    if let Some(p) = &paint {
        p.icon.borrow().set(Some(&area));
    }
    area.set_draw_func(move |a, c, w, h| {
        c.translate(((w - 20) / 2) as f64, ((h - 20) / 2) as f64);
        let fg = a.color();
        c.set_source_rgba(
            fg.red() as f64,
            fg.green() as f64,
            fg.blue() as f64,
            fg.alpha() as f64,
        );
        c.set_line_join(gtk::cairo::LineJoin::Round);
        c.set_line_cap(gtk::cairo::LineCap::Round);
        c.set_line_width(1.7);
        match key {
            "Enlace" => {
                c.translate(10., 10.);
                c.rotate(-std::f64::consts::FRAC_PI_4);
                for _ in 0..2 {
                    c.move_to(-2., -3.5);
                    c.line_to(-6., -3.5);
                    c.arc_negative(
                        -6.,
                        0.,
                        3.5,
                        -std::f64::consts::FRAC_PI_2,
                        -3. * std::f64::consts::FRAC_PI_2,
                    );
                    c.line_to(-2., 3.5);
                    let _ = c.stroke();
                    c.rotate(std::f64::consts::PI);
                }
                line(c, &[(-4., 0.), (4., 0.)]);
            }
            "Resaltado" => {
                line(c, &[(4., 10.), (13., 1.), (18., 6.), (9., 15.), (4., 10.)]);
                line(c, &[(6.5, 8.), (11., 12.5)]);
                line(c, &[(5., 11.), (2., 14.), (6., 14.), (7., 13.)]);
            }
            "Relleno" => {
                line(c, &[(2., 9.), (8.5, 2.5), (15., 9.), (8.5, 15.), (2., 9.)]);
                line(c, &[(4., 1.), (9., 6.)]);
                line(c, &[(3., 9.), (14., 9.)]);
                c.move_to(17., 10.);
                c.curve_to(11., 17., 23., 17., 17., 10.);
                let _ = c.fill();
            }
            _ => {
                let small = key == "Reducir fuente";
                let x = if key == "Color" { 10. } else { 7. };
                let y = if key == "Color" { 14. } else { 16. };
                let r = if small { 4. } else { 5. };
                line(c, &[(x - r, y), (x, y - 2.4 * r), (x + r, y)]);
                line(
                    c,
                    &[(x - r * 0.66, y - r * 0.77), (x + r * 0.66, y - r * 0.77)],
                );
                if key != "Color" {
                    let (a, b) = if small { (5., 8.) } else { (7., 4.) };
                    line(c, &[(13., a), (16., b), (19., a)]);
                }
            }
        }
        if let Some(p) = &paint {
            c.set_source_rgba(0.5, 0.5, 0.5, 0.5);
            c.rectangle(0., 16., 20., 4.);
            let _ = c.fill();
            source(c, p.value.get());
            c.rectangle(0.5, 16.5, 19., 3.);
            let _ = c.fill();
        }
    });
    area
}

pub fn decorate(b: &Button, key: &'static str) {
    let markup = match key {
        "Negrita" => "<b>B</b>",
        "Cursiva" => "<i>I</i>",
        "Subrayado" => "<u>U</u>",
        "Tachado" => "<s>abc</s>",
        "Enlace" | "Aumentar fuente" | "Reducir fuente" => {
            b.set_child(Some(&glyph(key, None)));
            b.add_css_class("compact-format");
            return;
        }
        _ => return,
    };
    let l = Label::new(None);
    l.set_markup(markup);
    b.set_child(Some(&l));
    b.add_css_class("compact-format");
}
const COLORS: [u32; 32] = [
    0xffffff, 0xe7e6e6, 0xbfbfbf, 0x909090, 0x595959, 0x404040, 0x262626, 0x000000, 0xffc5cb,
    0xffdcb5, 0xfff29e, 0xb8efbc, 0xaaeceb, 0xbcdcff, 0xd6caff, 0xf7c0ee, 0xd92931, 0xff902e,
    0xffed42, 0x43bd63, 0x16b4bd, 0x2678e3, 0x8855de, 0xde419b, 0x941126, 0xaf4e13, 0x906814,
    0x13703f, 0x006875, 0x164887, 0x57318e, 0x952467,
];
