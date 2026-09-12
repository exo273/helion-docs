use super::*;
use crate::table::Grid;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Look {
    pub fill: [u32; 5],
    pub ink: [Option<u32>; 5],
    pub border: Option<u32>,
    pub flags: [bool; 4],
}
const THEMES: [(&str, [u32; 6], [bool; 4]); 9] = [
    (
        "Original",
        [0xe6f0ff, 0xffffff, 0xf0f5fa, 0xd1e5fa, 0x162f4d, 0x9aaec8],
        [true, false, false, false],
    ),
    (
        "Nord",
        [0x21436b, 0xffffff, 0xedf4fd, 0xd1e5fa, 0x162f4d, 0xcbd9ea],
        [true, true, false, false],
    ),
    (
        "Salvia",
        [0x14675b, 0xfafffc, 0xe1f4eb, 0xbce5d4, 0x123d35, 0],
        [true, true, true, false],
    ),
    (
        "Lino",
        [0xf0e6d7, 0xfffcf6, 0xf7f2eb, 0xe8d6be, 0x44352b, 0xc7b7a1],
        [true, false, false, true],
    ),
    (
        "Coral",
        [0xae402c, 0xffffff, 0xfff0e9, 0xffd2c2, 0x58281d, 0xf0b5a3],
        [true, true, false, true],
    ),
    (
        "Iris",
        [0x5f479d, 0xfffeff, 0xf3efff, 0xe0d6ff, 0x392966, 0],
        [true, true, false, false],
    ),
    (
        "Grafito",
        [0x252a33, 0xffffff, 0xf2f3f5, 0xdedfe4, 0x1f232a, 0xa9b0ba],
        [true, false, true, false],
    ),
    (
        "Boreal",
        [0x84e3dd, 0x142338, 0x1f354c, 0x295069, 0xeaf6ff, 0],
        [true, true, false, true],
    ),
    (
        "Eclipse",
        [0x39344d, 0x211f30, 0x302d42, 0x504668, 0xfaf7ff, 0x625a7a],
        [true, true, true, false],
    ),
];
impl Default for Look {
    fn default() -> Self {
        Self::preset(0)
    }
}
impl Look {
    pub fn preset(i: usize) -> Self {
        let (_, [head, body, stripe, accent, text, border], flags) = THEMES[i];
        let title = if matches!(i, 0 | 3 | 7) {
            text
        } else {
            0xffffff
        };
        Self {
            fill: [head, body, stripe, accent, head],
            ink: if i == 0 {
                [None; 5]
            } else {
                [title, text, text, text, title].map(Some)
            },
            border: (border != 0).then_some(border),
            flags,
        }
    }
    pub fn paint(&self, i: usize, j: usize, last: bool) -> (u32, Option<u32>) {
        let [head, stripes, first, total] = self.flags;
        let z = if head && i == 0 {
            0
        } else if total && last {
            4
        } else if first && j == 0 {
            3
        } else if stripes && i.is_multiple_of(2) {
            2
        } else {
            1
        };
        (self.fill[z], self.ink[z])
    }
}
fn rgba(n: u32) -> gdk::RGBA {
    let f = |s: u32| ((n >> s) & 255) as f32 / 255.;
    gdk::RGBA::new(f(16), f(8), f(0), 1.)
}
fn sample(look: Rc<Cell<Look>>, large: bool, labels: Vec<Vec<String>>) -> DrawingArea {
    let a = DrawingArea::builder()
        .content_width(if large { 245 } else { 82 })
        .content_height(if large { 158 } else { 48 })
        .build();
    a.set_draw_func(move |_, c, w, h| {
        let look = look.get();
        let set = |n| {
            let v = rgba(n);
            c.set_source_rgb(v.red() as f64, v.green() as f64, v.blue() as f64)
        };
        let dx = w as f64 / 3.;
        let dy = h as f64 / 5.;
        for i in 0..5 {
            for j in 0..3 {
                let (bg, fg) = look.paint(i, j, i == 4);
                let x = dx * j as f64;
                let y = dy * i as f64;
                set(bg);
                c.rectangle(x, y, dx, dy);
                let _ = c.fill();
                if let Some(n) = look.border {
                    set(n);
                    c.rectangle(x, y, dx, dy);
                    c.set_line_width(0.65);
                    let _ = c.stroke();
                }
                set(fg.unwrap_or(0x20242b));
                if large {
                    let fallback = [
                        ["Zona", "Cantidad", "Importe"],
                        ["Norte", "15", "120"],
                        ["Centro", "10", "80"],
                        ["Sur", "20", "160"],
                        ["Total", "45", "360"],
                    ];
                    let text = labels
                        .get(i)
                        .and_then(|v| v.get(j))
                        .filter(|t| !t.is_empty())
                        .map_or(fallback[i][j], String::as_str);
                    let _ = c.save();
                    c.rectangle(x + 4., y, dx - 8., dy);
                    c.clip();
                    c.move_to(x + 7., y + dy / 2. + 4.);
                    c.set_font_size(12.);
                    let _ = c.show_text(text);
                    let _ = c.restore();
                } else {
                    c.rectangle(x + 4., y + dy / 2., dx * 0.52, 1.5);
                    let _ = c.fill();
                }
            }
        }
    });
    a
}
