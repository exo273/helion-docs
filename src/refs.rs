use super::*;
use std::collections::{HashMap, HashSet};
use std::ops::Range;
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Field {
    Note(bool, String, String),
    Cite(String, String),
    Cross(String, bool),
}
pub fn uid() -> String {
    format!("M{}", glib::uuid_string_random().replace('-', ""))
}
#[derive(Clone)]
pub struct Target {
    pub i: usize,
    pub at: usize,
    pub name: String,
    pub title: String,
    pub level: u8,
}
impl Doc {
    pub fn ranges(&self) -> Vec<Range<usize>> {
        self.text
            .split('\n')
            .scan(0, |pos, t| {
                let r = *pos..*pos + t.len();
                *pos = r.end + 1;
                Some(r)
            })
            .collect()
    }
    pub fn targets(&self) -> Vec<Target> {
        self.ranges()
            .into_iter()
            .enumerate()
            .filter_map(|(i, r)| {
                let p = &self.paras[i];
                if p.level == 0 && p.bookmark.is_empty() {
                    return None;
                }
                let title = self
                    .runs(r.clone())
                    .filter(|(_, f)| f.field.is_none())
                    .map(|(a, _)| &self.text[a])
                    .collect::<String>()
                    .replace(['\t', '\u{2028}', '\u{fffc}'], " ");
                Some(Target {
                    i,
                    at: r.start,
                    name: p.bookmark.clone(),
                    title: if title.trim().is_empty() {
                        "Sin título".into()
                    } else {
                        title
                    },
                    level: p.level,
                })
            })
            .collect()
    }
    fn ensure_targets(&mut self) {
        let mut names = HashSet::new();
        for p in &mut self.paras {
            if (p.level > 0 && p.bookmark.is_empty())
                || (!p.bookmark.is_empty() && !names.insert(p.bookmark.clone()))
            {
                p.bookmark = uid();
            }
        }
    }
    fn shell(&self) -> Doc {
        Doc {
            styles: self.styles.clone(),
            language: self.language.clone(),
            warnings: self.warnings.clone(),
            initial: self.initial.clone(),
            paras: vec![],
            ..Default::default()
        }
    }
    fn begin(&mut self, p: Para) {
        if !self.paras.is_empty() {
            self.append("\n", &Font::default())
        }
        self.paras.push(p)
    }
}
