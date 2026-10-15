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
    pub fn normalize(&mut self) {
        self.changes
            .sort_by_key(|c| (c.range.start, c.removed.is_empty()));
        let mut out: Vec<Change> = vec![];
        for c in self.changes.drain(..) {
            if let Some(last) = out.last_mut()
                && last.by.author == c.by.author
                && last.source_id == c.source_id
                && last.range.end == c.range.start
                && last.removed.is_empty()
                && c.removed.is_empty()
            {
                last.range.end = c.range.end;
            } else {
                out.push(c)
            }
        }
        self.changes = out
    }
    pub fn remap(&mut self, src: &Doc, map: &[(Range<usize>, Range<usize>)], text: &str) {
        self.track = src.review.track;
        if src.review.empty() {
            return;
        }
        let point = |x: usize| {
            let idx = map.partition_point(|(a, _)| a.end < x);
            let Some((old, new)) = map.get(idx).or_else(|| map.last()) else {
                return 0;
            };
            let pos = if x >= old.end {
                new.end
            } else {
                new.start + x.saturating_sub(old.start).min(new.len())
            };
            text.floor_char_boundary(pos.min(text.len()))
        };
        let shift = |r: &Range<usize>| {
            let a = point(r.start);
            let b = if r.is_empty() { a } else { point(r.end) };
            a.min(b)..a.max(b)
        };
        self.comments = src
            .review
            .comments
            .iter()
            .cloned()
            .map(|mut t| {
                t.range = shift(&t.range);
                t
            })
            .collect();
        self.changes = src
            .review
            .changes
            .iter()
            .cloned()
            .filter_map(|mut c| {
                c.range = shift(&c.range);
                (!c.removed.is_empty() || !c.range.is_empty()).then_some(c)
            })
            .collect();
        self.normalize();
    }
}
