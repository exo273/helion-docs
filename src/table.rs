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
impl Grid {
    pub fn at(d: &Doc, pos: usize) -> Option<Self> {
        let index = d.index(pos);
        d.paras[index].table.as_ref()?;
        let mut first = index;
        while !d.table_start(first) {
            first -= 1
        }
        let mut start = d.paragraph(pos).start;
        for _ in first..index {
            start = d.paragraph(start - 1).start;
        }
        let mut rows = vec![];
        for k in first..d.paras.len() {
            let range = d.paragraph(start);
            let cells: Vec<_> = d.text[range.clone()]
                .split('\t')
                .scan(start, |at, t| {
                    let r = *at..*at + t.len();
                    *at = r.end + 1;
                    Some(r)
                })
                .collect();
            let row = d.paras[k].table.as_ref()?.normalized(cells.len());
            start = range.end + 1;
            rows.push(RowInfo { range, cells, row });
            if d.table_end(k) {
                break;
            }
        }
        let i = index - first;
        let j = rows[i].cells.partition_point(|r| r.end < pos);
        Some(Self { first, rows, i, j })
    }
    fn current(&self) -> &RowInfo {
        &self.rows[self.i]
    }
}
impl State {
    pub fn insert_table(&mut self, text: &str) {
        self.block(text, |p| p.table = Some(GridRow::default()));
        let first = self.doc.index(self.pos);
        for (k, t) in text.split('\n').enumerate() {
            let mut row = GridRow::default().normalized(t.split('\t').count());
            row.start = k == 0;
            row.repeat = k == 0;
            self.doc().paras[first + k].table = Some(row);
        }
    }
    pub fn table_tab(&mut self, back: bool) {
        let Some(g) = Grid::at(&self.doc, self.pos) else {
            return;
        };
        let row = g.current();
        let target = if back {
            if g.j > 0 {
                Some(row.cells[g.j - 1].start)
            } else if g.i > 0 {
                Some(g.rows[g.i - 1].cells.last().unwrap().start)
            } else {
                None
            }
        } else if g.j + 1 < row.cells.len() {
            Some(row.cells[g.j + 1].start)
        } else if g.i + 1 < g.rows.len() {
            Some(g.rows[g.i + 1].range.start)
        } else {
            None
        };
        if let Some(at) = target {
            self.go(at, false)
        } else if !back {
            let _ = self.table_edit("Añadir fila");
        }
    }
    fn splice(&mut self, r: Range<usize>, s: &str) {
        let f = self.doc.font(r.start);
        self.doc().replace(r, s, &f);
    }
}
