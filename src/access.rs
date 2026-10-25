use super::*;
use gtk::{
    AccessibleTextGranularity as Unit, AccessibleTextRange as TextRange, subclass::prelude::*,
};
use unicode_segmentation::UnicodeSegmentation;

fn byte(s: &str, n: u32) -> usize {
    s.char_indices().nth(n as usize).map_or(s.len(), |p| p.0)
}
fn chars(s: &str, n: usize) -> u32 {
    s[..n].chars().count() as u32
}

mod imp {
    use super::*;
    #[derive(Default)]
    pub struct Canvas {
        pub doc: RefCell<Rc<Doc>>,
        pub cursor: Cell<u32>,
        pub anchor: Cell<u32>,
        pub lines: RefCell<Vec<usize>>,
        pub cell: RefCell<String>,
    }
    #[glib::object_subclass]
    impl ObjectSubclass for Canvas {
        const NAME: &'static str = "MeridianDocumentCanvas";
        type Type = super::Canvas;
        type ParentType = DrawingArea;
        type Interfaces = (gtk::AccessibleText,);
        fn class_init(klass: &mut Self::Class) {
            klass.set_accessible_role(gtk::AccessibleRole::TextBox);
        }
    }
    impl ObjectImpl for Canvas {}
    impl WidgetImpl for Canvas {}
    impl DrawingAreaImpl for Canvas {}
    impl AccessibleTextImpl for Canvas {
        fn contents(&self, start: u32, end: u32) -> Option<glib::Bytes> {
            let d = self.doc.borrow();
            let s = &d.text;
            let a = byte(s, start);
            let b = byte(s, end).max(a);
            let mut bytes = s.as_bytes()[a..b].to_vec();
            bytes.push(0);
            Some(glib::Bytes::from_owned(bytes))
        }
        fn contents_at(&self, offset: u32, unit: Unit) -> Option<(u32, u32, glib::Bytes)> {
            let d = self.doc.borrow();
            let s = &d.text;
            let at = byte(s, offset);
            if at == s.len() {
                return None;
            }
            let (a, b) = match unit {
                Unit::Line => {
                    let lines = self.lines.borrow();
                    let i = lines.partition_point(|&start| start <= at);
                    (
                        *lines.get(i.checked_sub(1)?)?,
                        lines.get(i).copied().unwrap_or(s.len()),
                    )
                }
                Unit::Paragraph => {
                    let r = d.paragraph(at);
                    (r.start, (r.end + 1).min(s.len()))
                }
                Unit::Word | Unit::Sentence => {
                    let (start, t) = if unit == Unit::Word {
                        s.split_word_bound_indices()
                            .find(|(p, t)| p + t.len() > at)?
                    } else {
                        s.split_sentence_bound_indices()
                            .find(|(p, t)| p + t.len() > at)?
                    };
                    (start, start + t.len())
                }
                _ => (at, at + s[at..].chars().next()?.len_utf8()),
            };
            Some((
                chars(s, a),
                chars(s, b),
                glib::Bytes::from_owned(s.as_bytes()[a..b].to_vec()),
            ))
        }
        fn caret_position(&self) -> u32 {
            self.cursor.get()
        }
        fn selection(&self) -> Vec<TextRange> {
            let (a, b) = (self.cursor.get(), self.anchor.get());
            if a == b {
                vec![]
            } else {
                vec![TextRange::new(a.min(b) as usize, a.abs_diff(b) as usize)]
            }
        }
        fn default_attributes(&self) -> Vec<(glib::GString, glib::GString)> {
            vec![
                ("editable".into(), "true".into()),
                (
                    "language".into(),
                    self.doc.borrow().language.as_str().into(),
                ),
            ]
        }
        fn attributes(&self, _: u32) -> Vec<(TextRange, glib::GString, glib::GString)> {
            vec![]
        }
    }
}
glib::wrapper! {
    pub struct Canvas(ObjectSubclass<imp::Canvas>)
    @extends DrawingArea,gtk::Widget,
    @implements gtk::Accessible,gtk::AccessibleText,gtk::Buildable,gtk::ConstraintTarget;
}
