use super::*;
use std::ops::Range;

#[derive(Clone, Debug, PartialEq)]
pub struct By {
    pub author: String,
    pub date: String,
}
impl By {
    pub fn now() -> Self {
        Self {
            author: author(),
            date: glib::DateTime::now_utc()
                .unwrap()
                .format("%FT%TZ")
                .unwrap()
                .into(),
        }
    }
}
fn author() -> String {
    fs::read_to_string(data().join("reviewer"))
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| glib::real_name().to_string_lossy().into_owned())
}
#[derive(Clone, Debug, PartialEq)]
pub struct Post {
    pub by: By,
    pub text: String,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Thread {
    pub range: Range<usize>,
    pub posts: Vec<Post>,
    pub resolved: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Change {
    pub source_id: Option<String>,
    pub range: Range<usize>,
    pub by: By,
    pub removed: String,
    pub font: Font,
}
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Review {
    pub track: bool,
    pub comments: Vec<Thread>,
    pub changes: Vec<Change>,
}
impl Review {
    pub fn empty(&self) -> bool {
        self.comments.is_empty() && self.changes.is_empty()
    }
    // Anchors are byte offsets into the final text. A deletion occupies a point.
    pub fn shift(&mut self, r: Range<usize>, n: usize) {
        if self.empty() {
            return;
        }
        let a = r.start;
        let b = r.end;
        let map = |x: usize| {
            if x <= a {
                x
            } else if x >= b {
                x - r.len() + n
            } else {
                a
            }
        };
        for t in &mut self.comments {
            let old = t.range.clone();
            t.range = if old.start >= b && !old.is_empty() {
                old.start - r.len() + n..old.end - r.len() + n
            } else if old.end <= a {
                old
            } else {
                old.start.min(a)..if old.end <= b { a + n } else { map(old.end) }
            };
        }
        let mut out = vec![];
        for mut c in self.changes.drain(..) {
            let x = c.range.start;
            let y = c.range.end;
            if !c.removed.is_empty() {
                let p = map(x);
                c.range = p..p;
                out.push(c);
                continue;
            }
            if y <= a {
                out.push(c);
                continue;
            }
            if x < a {
                let mut left = c.clone();
                left.range.end = a;
                out.push(left)
            }
            if y > b {
                c.range = x.max(b) - r.len() + n..y - r.len() + n;
                out.push(c)
            }
        }
        self.changes = out;
    }
}
