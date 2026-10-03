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
    fn copy_row(&mut self, src: &Doc, i: usize, r: Range<usize>) {
        self.begin(src.paras[i].clone());
        let pos = self.text.len();
        for (part, font) in src.runs(r.clone()) {
            self.append(&src.text[part], font)
        }
        self.images.extend(
            src.images
                .range(r.clone())
                .map(|(&k, v)| (pos + (k - r.start), v.clone())),
        );
    }
    fn numbered(&mut self) {
        let mut counts = [0; 2];
        let mut updates = vec![];
        for (i, r) in self.ranges().into_iter().enumerate() {
            let kind = &self.paras[i].role;
            if matches!(kind.as_str(), "Figura" | "Tabla") {
                let count = &mut counts[usize::from(kind == "Tabla")];
                *count += 1;
                let text = &self.text[r.clone()];
                let prefix = format!("{kind} {count} · ");
                let end = text.find(" · ").map_or(0, |k| k + " · ".len());
                if !text.starts_with(&prefix) {
                    updates.push((r.start..r.start + end, prefix, self.font(r.start)))
                }
            }
        }
        for (r, t, f) in updates.into_iter().rev() {
            self.replace(r, &t, &f)
        }
    }
    fn regenerate(&self, pages: &HashMap<String, u32>) -> Self {
        let targets = self.targets();
        let mut next = self.shell();
        let mut citations: Vec<String> = vec![];
        for span in &self.spans {
            if let Some(Field::Cite(source, _)) = &span.style.field
                && !citations.contains(source)
            {
                citations.push(source.clone())
            }
        }
        let mut notes = [0; 2];
        for (i, r) in self.ranges().into_iter().enumerate() {
            let p = &self.paras[i];
            if matches!(p.role.as_str(), "tocrow" | "bibrow") {
                continue;
            }
            next.begin(p.clone());
            for (part, f) in self.runs(r) {
                let mut style = f.clone();
                let value = match &f.field {
                    Some(Field::Note(end, _, _)) => {
                        let n = &mut notes[usize::from(*end)];
                        *n += 1;
                        format!("[{n}]")
                    }
                    Some(Field::Cite(source, _)) => format!(
                        "[{}]",
                        1 + citations.iter().position(|t| t == source).unwrap()
                    ),
                    Some(Field::Cross(name, page)) => {
                        style.link = Some(format!("#{name}"));
                        targets.iter().find(|t| t.name == *name).map_or_else(
                            || "Referencia perdida".into(),
                            |t| {
                                if *page {
                                    format!("pág. {}", pages.get(name).copied().unwrap_or(1))
                                } else {
                                    t.title.clone()
                                }
                            },
                        )
                    }
                    None => self.text[part.clone()].into(),
                };
                let pos = next.text.len();
                if f.field.is_none() {
                    next.images.extend(
                        self.images
                            .range(part.clone())
                            .map(|(&k, v)| (pos + (k - part.start), v.clone())),
                    )
                }
                next.append(&value, &style);
            }
            if p.role == "toc" {
                for t in targets.iter().filter(|t| t.level > 0) {
                    let indent = 12. * (t.level - 1) as f64;
                    let w = self.section(i).geometry().0;
                    next.begin(Para {
                        role: "tocrow".into(),
                        indent,
                        tabs: vec![(w - indent - 36.).max(20.)],
                        after: 4.,
                        ..Default::default()
                    });
                    let f = Font {
                        size: 11.,
                        ink: 0x235585,
                        bold: t.level == 1,
                        link: Some(format!("#{}", t.name)),
                        ..Default::default()
                    };
                    next.append(
                        &format!("{}\t{}", t.title, pages.get(&t.name).copied().unwrap_or(1)),
                        &f,
                    );
                }
            } else if p.role == "bib" {
                for (k, source) in citations.iter().enumerate() {
                    next.begin(Para {
                        role: "bibrow".into(),
                        indent: 22.,
                        first: -22.,
                        ..Default::default()
                    });
                    next.append(&format!("[{}]   {}", k + 1, source), &Font::default())
                }
            }
        }
        next
    }
}
