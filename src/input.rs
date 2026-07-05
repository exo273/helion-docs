use super::*;
use gdk::{Key as K, ModifierType as M};
use glib::Propagation::{Proceed, Stop};
use unicode_segmentation::UnicodeSegmentation;
thread_local! {static CLIP: RefCell<Option<(gdk::ContentProvider,State)>>=const{RefCell::new(None)};}
