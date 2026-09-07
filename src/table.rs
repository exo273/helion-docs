use super::*;
use crate::table_style::Look;
use std::ops::Range;

pub const PARA: char = '\u{2029}';
#[derive(Clone, Debug, PartialEq)]
pub struct GridCell {
    pub span: usize,
    pub fill: Option<u32>,
}
impl Default for GridCell {
    fn default() -> Self {
        Self {
            span: 1,
            fill: None,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Default)]
pub struct GridRow {
    pub cells: Vec<GridCell>,
    pub widths: Vec<f64>,
    pub height: f64,
    pub repeat: bool,
    pub keep: bool,
    pub start: bool,
    pub look: Look,
}
impl GridRow {
    pub fn normalized(&self, n: usize) -> Self {
        let mut r = self.clone();
        r.cells.resize(n, GridCell::default());
        let size = r.cells.iter().map(|c| c.span).sum::<usize>();
        r.widths.resize(size, 1.);
        r
    }
    pub fn column(&self, j: usize) -> usize {
        self.cells[..j].iter().map(|c| c.span).sum()
    }
    pub fn sizes(&self, width: f64) -> Vec<f64> {
        let sum = self.widths.iter().sum::<f64>();
        self.widths.iter().map(|w| w / sum * width).collect()
    }
    pub fn geometry(&self, width: f64) -> Vec<(f64, f64)> {
        let widths = self.sizes(width);
        let mut x = 0.;
        let mut i = 0;
        self.cells
            .iter()
            .map(|cell| {
                let w = widths[i..i + cell.span].iter().sum::<f64>();
                i += cell.span;
                x += w;
                (x - w, w)
            })
            .collect()
    }
}
#[derive(Clone)]
pub struct RowInfo {
    pub range: Range<usize>,
    pub cells: Vec<Range<usize>>,
    pub row: GridRow,
}
impl Doc {
    pub fn table_start(&self, i: usize) -> bool {
        i == 0
            || self.paras[i - 1].table.is_none()
            || self.paras[i].section.is_some()
            || self.paras[i].table.as_ref().is_some_and(|r| r.start)
    }
    pub fn table_end(&self, i: usize) -> bool {
        self.paras.get(i + 1).is_none_or(|p| p.table.is_none()) || self.table_start(i + 1)
    }
}
pub struct Grid {
    pub first: usize,
    pub rows: Vec<RowInfo>,
    pub i: usize,
    pub j: usize,
}
