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
}
