use super::*;
use gtk::cairo::{self, Context};
use std::f64::consts::TAU;
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Flow {
    #[default]
    Inline,
    Left,
    Right,
    Block,
}
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Source {
    pub kind: String,
    pub text: String,
    pub color: u32,
}
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub at: usize,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}
impl Frame {
    pub fn drag_scale(self, corner: usize, dx: f64, dy: f64) -> f64 {
        let x = if corner % 2 == 0 { -dx } else { dx };
        let y = if corner < 2 { -dy } else { dy };
        (1. + (x * self.w + y * self.h) / (self.w * self.w + self.h * self.h).max(0.01)).max(0.05)
    }

    pub fn corners(self) -> [(f64, f64); 4] {
        [
            (self.x, self.y),
            (self.x + self.w, self.y),
            (self.x, self.y + self.h),
            (self.x + self.w, self.y + self.h),
        ]
    }
}
impl Doc {
    pub fn object_flow(&self, at: usize) -> Flow {
        let mode = self.images[&at].flow;
        if mode == Flow::Inline
            || self.paras[self.index(at)].table.is_some()
            || self
                .images
                .range(self.paragraph(at).start..at)
                .any(|(_, v)| v.flow != Flow::Inline)
        {
            Flow::Inline
        } else {
            mode
        }
    }
}
impl Image {
    pub fn fit(&self, width: f64, height: f64, flow: Flow) -> (f64, f64) {
        let available = if matches!(flow, Flow::Left | Flow::Right) {
            width * 0.62
        } else {
            width
        };
        let k = (available.max(1.) / self.w)
            .min(height.max(1.) / self.h)
            .min(1.);
        (self.w * k, self.h * k)
    }
    pub fn resize(&mut self, w: f64) {
        let ratio = self.h / self.w;
        self.w = w.clamp(1., (4000. / ratio).clamp(1., 4000.));
        self.h = self.w * ratio;
    }
}
const CHARTS: [(&str, &str); 4] = [
    ("bars", "Columnas"),
    ("lineChart", "Líneas"),
    ("pie", "Circular"),
    ("ring", "Anillo"),
];
fn rgb(n: u32) -> (f64, f64, f64) {
    let f = |i: u32| ((n >> i) & 255) as f64 / 255.;
    (f(16), f(8), f(0))
}
fn color(c: &Context, n: u32) {
    let (r, g, b) = rgb(n);
    c.set_source_rgb(r, g, b)
}
impl Source {
    pub fn sample(kind: &str) -> Self {
        let text = if kind == "text" {
            "Escribe aquí"
        } else if shapes::lookup(kind).is_some() {
            ""
        } else {
            "24 48 36 72"
        };
        Self {
            kind: kind.into(),
            text: text.into(),
            color: 0x3269cc,
        }
    }
    fn ratio(&self) -> f64 {
        match self.kind.as_str() {
            "text" => 2.6,
            "ring" | "pie" => 1.,
            "bars" | "lineChart" => 1.7,
            k => shapes::ratio(k),
        }
    }
    fn draw(&self, c: &Context, w: f64, h: f64) -> Result<()> {
        let kind = self.kind.as_str();
        color(c, self.color);
        if shapes::lookup(kind).is_some() {
            shapes::path(c, kind, w, h);
            if kind == "line" {
                c.set_line_width(h * 0.25);
                let _ = c.stroke();
            } else {
                let _ = c.fill();
            }
        } else if kind == "text" {
            c.set_source_rgba(0.97, 0.98, 1., 1.);
            c.rectangle(0., 0., w, h);
            let _ = c.fill();
            color(c, self.color);
            c.rectangle(0., 0., w * 0.022, h);
            let _ = c.fill();
            let l = pangocairo::functions::create_layout(c);
            l.set_text(&self.text);
            l.set_width((w * 0.86 * 1024.) as i32);
            l.set_wrap(gtk::pango::WrapMode::WordChar);
            let mut font = gtk::pango::FontDescription::from_string("Sans");
            for size in (8..=16).rev() {
                font.set_absolute_size(w / 240. * size as f64 * 1024.);
                l.set_font_description(Some(&font));
                if l.pixel_size().1 as f64 <= h * 0.88 {
                    break;
                }
            }
            let th = l.pixel_size().1 as f64;
            if th > h * 0.92 {
                return Err("El texto es demasiado largo para este cuadro.".into());
            }
            c.move_to(w * 0.07, (h - th) / 2.);
            pangocairo::functions::show_layout(c, &l);
        } else {
            let values: Vec<f64> = self
                .text
                .split(|ch: char| ch.is_whitespace() || ch == ';')
                .filter(|t| !t.is_empty())
                .map(|t| t.replace(',', ".").parse().unwrap_or(-1.))
                .collect();
            let total = values.iter().sum::<f64>();
            if !(2..=30).contains(&values.len())
                || !total.is_finite()
                || total <= 0.
                || values.iter().any(|v| *v < 0.)
            {
                return Err("Usa de 2 a 30 valores positivos separados por espacios.".into());
            }
            let max = values.iter().copied().fold(0., f64::max);
            let step = w / values.len() as f64;
            let mut angle = -TAU / 4.;
            for (i, v) in values.iter().enumerate() {
                let x = step * (i as f64 + 0.5);
                let y = h * (0.92 - 0.8 * v / max);
                match kind {
                    "bars" => {
                        c.rectangle(x - step * 0.34, y, step * 0.68, h * 0.92 - y);
                        let _ = c.fill();
                    }
                    "lineChart" => {
                        c.line_to(x, y);
                    }
                    _ => {
                        let end = angle + v / total * TAU;
                        color(
                            c,
                            [self.color, 0x42b5a4, 0xf7b354, 0xdd6c65, 0x8e74c5][i % 5],
                        );
                        c.arc(w / 2., h / 2., h * 0.48, angle, end);
                        if kind == "ring" {
                            c.arc_negative(w / 2., h / 2., h * 0.27, end, angle)
                        } else {
                            c.line_to(w / 2., h / 2.)
                        }
                        c.close_path();
                        let _ = c.fill();
                        angle = end;
                    }
                }
            }
            if kind == "lineChart" {
                c.set_line_width(h * 0.035);
                c.set_line_join(cairo::LineJoin::Round);
                let _ = c.stroke();
            }
            if matches!(kind, "lineChart" | "bars") {
                c.set_font_size((step * 0.24).min(h * 0.08));
                for (i, v) in values.iter().enumerate() {
                    let text = v.to_string();
                    let tw = c.text_extents(&text).map_or(0., |e| e.width());
                    if tw < step {
                        c.move_to(
                            step * (i as f64 + 0.5) - tw / 2.,
                            h * (0.88 - 0.8 * v / max),
                        );
                        let _ = c.show_text(&text);
                    }
                }
            }
        }
        Ok(())
    }
    pub fn render(&self) -> Result<Image> {
        let w = if shapes::lookup(&self.kind).is_some() {
            120.
        } else {
            240.
        };
        let h = w / self.ratio();
        let surf = cairo::ImageSurface::create(
            cairo::Format::ARgb32,
            (w * 3.) as i32,
            (h * 3.).ceil() as i32,
        )
        .map_err(|e| e.to_string())?;
        let c = Context::new(&surf).map_err(|e| e.to_string())?;
        c.scale(3., 3.);
        self.draw(&c, w, h)?;
        let mut png = vec![];
        surf.write_to_png(&mut png).map_err(|e| e.to_string())?;
        Ok(Image {
            w,
            h,
            png: png.into(),
            alt: self.text.clone(),
            source: Some(self.clone()),
            crop: [0; 4],
            flow: Flow::Inline,
        })
    }
}
impl State {
    fn selected_image(&self) -> Option<usize> {
        let at = self.selection().start;
        if self.doc.images.contains_key(&at) {
            Some(at)
        } else if self.selection().is_empty() {
            at.checked_sub(3)
                .filter(|k| self.doc.images.contains_key(k))
        } else {
            None
        }
    }
    pub fn move_image(&mut self, at: usize, to: usize, right: bool) {
        let mut im = self.doc.images[&at].clone();
        if matches!(im.flow, Flow::Left | Flow::Right) {
            im.flow = if right { Flow::Right } else { Flow::Left }
        }
        let to = if im.flow == Flow::Inline {
            to
        } else {
            self.doc.paragraph(to).start
        };
        self.go(at, false);
        self.go(at + 3, true);
        self.replace("");
        self.go(
            if to > at {
                to.saturating_sub(3).max(at)
            } else {
                to
            },
            false,
        );
        self.insert_image(im)
    }
}
impl Ui {
    pub fn object_command(self: &Rc<Self>, key: &str) {
        if key == "Cuadro de texto" {
            self.object_options(None, Source::sample("text").render().unwrap());
            return;
        }
        if matches!(key, "Forma" | "Gráfico") {
            let (w, body) = self.dialog(key);
            let grid = gtk::Grid::builder()
                .column_spacing(5)
                .row_spacing(5)
                .column_homogeneous(true)
                .build();
            let choices: Vec<_> = if key == "Forma" {
                shapes::ITEMS.iter().map(|t| (t.0, t.1)).collect()
            } else {
                CHARTS.to_vec()
            };
            for (i, (kind, name)) in choices.into_iter().enumerate() {
                let sample = Source::sample(kind);
                let preview = DrawingArea::builder()
                    .content_width(76)
                    .content_height(58)
                    .build();
                preview.set_draw_func(move |_, c, w, h| {
                    let width = (w as f64 - 8.).min((h as f64 - 6.) * sample.ratio());
                    let height = width / sample.ratio();
                    c.translate((w as f64 - width) / 2., (h as f64 - height) / 2.);
                    let _ = sample.draw(c, width, height);
                });
                let weak = w.downgrade();
                let item = button(self, name, "", move |u| {
                    if let Some(w) = weak.upgrade() {
                        w.close()
                    }
                    u.object_options(None, Source::sample(kind).render().unwrap())
                });
                item.set_tooltip_text(Some(name));
                let col = Row::new(Vertical, 2);
                col.append(&preview);
                let title = Label::new(Some(name));
                title.set_max_width_chars(11);
                title.set_ellipsize(gtk::pango::EllipsizeMode::End);
                title.add_css_class("caption");
                col.append(&title);
                item.set_child(Some(&col));
                grid.attach(
                    &item,
                    i as i32 % if key == "Forma" { 6 } else { 4 },
                    i as i32 / 6,
                    1,
                    1,
                );
            }
            body.append(&grid);
            w.present();
            return;
        }
        let Some(at) = self.e.borrow().now.selected_image() else {
            self.error("Haz clic en una imagen, forma, gráfico o cuadro de texto.");
            return;
        };
        let old = self.e.borrow().now.doc.images[&at].clone();
        if key == "Reemplazar" {
            let u = self.clone();
            let revision = self.rev.get();
            glib::spawn_future_local(async move {
                let file = gtk::FileDialog::builder()
                    .title("Reemplazar imagen")
                    .build();
                if let Ok(path) = file.open_future(Some(&u.win)).await
                    && let Some(p) = path.path()
                    && revision == u.rev.get()
                {
                    match fs::read(p)
                        .map_err(|e| e.to_string())
                        .and_then(|b| word::image(&b, old.w))
                    {
                        Ok(mut im) => {
                            im.resize(old.w);
                            im.flow = old.flow;
                            im.alt = old.alt;
                            u.change(false, |s| {
                                s.doc().images.insert(at, im);
                            })
                        }
                        Err(e) => u.error(&e),
                    }
                }
            });
            return;
        }
        if key == "Pie de imagen" {
            let (w, b) = self.dialog(key);
            let entry = gtk::Entry::builder()
                .placeholder_text("Figura 1 · Descripción")
                .build();
            b.append(&entry);
            self.apply(&w, &b, move |u| {
                if entry.text().trim().is_empty() {
                    return false;
                }
                u.change(false, |s| {
                    let end = s.doc.paragraph(at).end;
                    s.go(end, false);
                    s.enter(false);
                    s.paras(|p| {
                        p.align = 1;
                        p.list = 0;
                        p.level = 0;
                    });
                    s.format(|f| {
                        f.size = 10.;
                        f.italic = true;
                        f.ink = 0x526079
                    });
                    s.replace(&entry.text())
                });
                true
            });
            return;
        }
        self.object_options(Some(at), old)
    }
}
