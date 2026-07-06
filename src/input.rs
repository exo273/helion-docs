use super::*;
use gdk::{Key as K, ModifierType as M};
use glib::Propagation::{Proceed, Stop};
use unicode_segmentation::UnicodeSegmentation;
thread_local! {static CLIP: RefCell<Option<(gdk::ContentProvider,State)>>=const{RefCell::new(None)};}
impl Ui {
    fn hit(&self, x: f64, y: f64) -> usize {
        let e = self.e.borrow();
        let b = &e.book;
        let k = self.scale();
        let step = GAP + b.paper.h * k;
        let n = (y / step) as usize;
        b.hit(
            n,
            (x - self.left(b.paper.w)) / k,
            (y - GAP - n as f64 * step) / k,
        )
    }
    pub fn clipboard(self: &Rc<Self>, cmd: &str) {
        let cb = self.area.clipboard();
        if cmd == "Pegar" {
            let copied = CLIP.with_borrow(|v| {
                v.as_ref()
                    .filter(|(p, _)| cb.content().as_ref() == Some(p))
                    .map(|(_, s)| s.clone())
            });
            if let Some(s) = copied {
                self.change(false, |st| st.paste(&s));
                return;
            }
            let u = self.clone();
            glib::spawn_future_local(async move {
                if let Ok(Some(s)) = cb.read_text_future().await {
                    let s = s.replace("\r\n", "\n").replace('\r', "\n");
                    if s.len() > 2_000_000 {
                        u.error("El texto es demasiado grande.");
                        return;
                    }
                    u.change(false, |st| st.replace(&s))
                } else if let Ok(Some(t)) = cb.read_texture_future().await {
                    let im = word::image(t.save_to_png_bytes().as_ref(), 380.);
                    if let Ok(im) = im {
                        u.change(false, |s| {
                            s.block("\u{fffc}", |p| p.image = Some(im.clone()))
                        })
                    }
                }
            });
            return;
        }
        let e = self.e.borrow();
        let r = e.now.selection();
        if r.is_empty() {
            return;
        }
        let owner = gdk::ContentProvider::for_value(&e.now.doc.text[r].to_value());
        if cb.set_content(Some(&owner)).is_err() {
            return;
        }
        CLIP.with_borrow_mut(|v| *v = Some((owner, e.now.clone())));
        drop(e);
        if cmd == "Cortar" {
            self.change(false, |s| s.replace(""))
        }
    }
}
