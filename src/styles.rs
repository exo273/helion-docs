use super::*;
use std::collections::{BTreeMap, HashMap};

pub type Styles = BTreeMap<String, Style>;
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Style {
    pub name: String,
    pub parent: String,
    pub character: bool,
    pub family: Option<String>,
    pub size: Option<f64>,
    pub ink: Option<u32>,
    pub bold: Option<bool>,
    pub italic: Option<bool>,
    pub underline: Option<bool>,
    pub level: Option<u8>,
    pub after: Option<f64>,
}
impl Style {
    fn inherit(&mut self, parent: &Self) {
        macro_rules! fill{($($key:ident),*)=>{$(if self.$key.is_none(){self.$key=parent.$key.clone();})*}}
        fill!(family, size, ink, bold, italic, underline, level, after);
    }
    pub fn apply(&self, f: &mut Font) {
        macro_rules! put{($($key:ident),*)=>{$(if let Some(v)=&self.$key{f.$key=v.clone();})*}}
        put!(family, size, ink, bold, italic, underline);
    }
    pub fn font(&self) -> Font {
        let mut f = Font::default();
        self.apply(&mut f);
        f
    }
}
pub fn resolve(map: &Styles, id: &str) -> Style {
    let mut out = map.get(id).cloned().unwrap_or_default();
    let mut next = out.parent.clone();
    for _ in 0..map.len() {
        let Some(parent) = map.get(&next) else { break };
        if parent.character != out.character {
            break;
        }
        out.inherit(parent);
        next = parent.parent.clone();
    }
    out
}
pub fn defaults() -> Styles {
    let mut out = Styles::new();
    out.insert(
        "Normal".into(),
        Style {
            name: "Normal".into(),
            after: Some(6.),
            ..Default::default()
        },
    );
    for n in 1..=9 {
        out.insert(
            format!("Heading{n}"),
            Style {
                name: format!("Título {n}"),
                parent: "Normal".into(),
                family: Some("Liberation Sans".into()),
                size: Some(match n {
                    1 => 25.,
                    2 => 18.,
                    _ => 14.,
                }),
                bold: Some(true),
                ink: Some(if n == 1 { 0x163766 } else { 0x215abd }),
                level: Some(n),
                after: Some(8.),
                ..Default::default()
            },
        );
    }
    out.insert(
        "Emphasis".into(),
        Style {
            name: "Énfasis".into(),
            character: true,
            italic: Some(true),
            ..Default::default()
        },
    );
    out
}
