// Geometry shared with Meridian Slides.
use gtk::cairo::Context;
use std::f64::consts::{PI, TAU};

// Internal identifier, translated label, editable DrawingML preset.
pub const ITEMS: [(&str, &str, &str); 28] = [
    ("rect", "Rectángulo", "rect"),
    ("roundRect", "Rectángulo redondeado", "roundRect"),
    ("ellipse", "Elipse", "ellipse"),
    ("triangle", "Triángulo", "triangle"),
    ("rtTriangle", "Triángulo rectángulo", "rtTriangle"),
    ("diamond", "Rombo", "diamond"),
    ("line", "Línea", "line"),
    ("pentagon", "Pentágono", "pentagon"),
    ("polygon", "Hexágono", "hexagon"),
    ("octagon", "Octágono", "octagon"),
    ("parallelogram", "Paralelogramo", "parallelogram"),
    ("trapezoid", "Trapecio", "trapezoid"),
    ("plus", "Cruz", "plus"),
    ("minus", "Menos", "mathMinus"),
    ("arrow", "Flecha", "rightArrow"),
    ("leftArrow", "Flecha izquierda", "leftArrow"),
    ("upArrow", "Flecha arriba", "upArrow"),
    ("downArrow", "Flecha abajo", "downArrow"),
    (
        "leftRightArrow",
        "Flecha horizontal doble",
        "leftRightArrow",
    ),
    ("upDownArrow", "Flecha vertical doble", "upDownArrow"),
    ("chevron", "Chevrón", "chevron"),
    ("bubble", "Bocadillo", "wedgeRectCallout"),
    ("star5", "Estrella", "star5"),
    ("star8", "Estrella de ocho puntas", "star8"),
    ("heart", "Corazón", "heart"),
    ("lightningBolt", "Rayo", "lightningBolt"),
    ("donut", "Anillo", "donut"),
    ("cloud", "Nube", "cloud"),
];
pub fn lookup(k: &str) -> Option<&'static (&'static str, &'static str, &'static str)> {
    ITEMS.iter().find(|s| s.0 == k)
}

pub fn ratio(k: &str) -> f64 {
    match k {
        "line" => 10.,
        "upArrow" | "downArrow" | "upDownArrow" | "lightningBolt" => 0.68,
        "star5" | "star8" | "plus" | "diamond" | "octagon" | "pentagon" | "donut" => 1.,
        "triangle" | "rtTriangle" | "heart" | "polygon" | "chevron" => 1.16,
        _ => 1.55,
    }
}
// Round a closed contour with tangent curves. Adjacent corners never
// consume more than half the length of a shared edge.
pub fn polygon(c: &Context, pts: &[(f64, f64)], fraction: f64) {
    if fraction <= 0. {
        for &(x, y) in pts {
            c.line_to(x, y)
        }
    } else {
        let n = pts.len();
        for (i, &(x, y)) in pts.iter().enumerate() {
            let lerp = |(a, b): (f64, f64), f: f64| (x + (a - x) * f, y + (b - y) * f);
            let prev = pts[(i + n - 1) % n];
            let next = pts[(i + 1) % n];
            let len = |(a, b): (f64, f64)| (a - x).hypot(b - y).max(1e-9);
            let radius = fraction.min(0.5) * len(prev).min(len(next));
            let a = lerp(prev, radius / len(prev));
            let b = lerp(next, radius / len(next));
            c.line_to(a.0, a.1);
            c.curve_to(
                x + (a.0 - x) / 3.,
                y + (a.1 - y) / 3.,
                x + (b.0 - x) / 3.,
                y + (b.1 - y) / 3.,
                b.0,
                b.1,
            );
        }
    }
    c.close_path()
}
pub fn path(c: &Context, k: &str, w: f64, h: f64) {
    rounded(c, k, w, h, None)
}
