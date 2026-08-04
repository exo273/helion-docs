use super::*;
use std::ops::Range;

pub const KEYS: &[(&str, &str)] = &[
    ("Nuevo", "Ctrl+N"),
    ("Abrir", "Ctrl+O"),
    ("Guardar", "Ctrl+S"),
    ("Guardar como", "Ctrl+Mayús+S / F12"),
    ("Imprimir", "Ctrl+P"),
    ("Cerrar", "Ctrl+W"),
    ("Buscar", "Ctrl+F / Ctrl+H"),
    ("Ortografía", "F7"),
    ("Enlace", "Ctrl+K"),
    ("Ayuda", "F1"),
    ("Deshacer", "Ctrl+Z"),
    ("Rehacer", "Ctrl+Y / Ctrl+Mayús+Z"),
    ("Seleccionar todo", "Ctrl+A"),
    ("Copiar", "Ctrl+C"),
    ("Cortar", "Ctrl+X"),
    ("Pegar", "Ctrl+V"),
    ("Pegar sin formato", "Ctrl+Mayús+V"),
    ("Negrita", "Ctrl+B"),
    ("Cursiva", "Ctrl+I"),
    ("Subrayado", "Ctrl+U"),
    ("Izquierda", "Ctrl+L"),
    ("Centrar", "Ctrl+E"),
    ("Derecha", "Ctrl+R"),
    ("Justificar", "Ctrl+J"),
    ("Sencillo", "Ctrl+1"),
    ("1,5 líneas", "Ctrl+5"),
    ("Doble", "Ctrl+2"),
    ("Salto de página", "Ctrl+Intro"),
    ("Salto de línea", "Mayús+Intro"),
    ("Cambiar de celda", "Tab / Mayús+Tab"),
    ("Acercar", "Ctrl++"),
    ("Alejar", "Ctrl+−"),
    ("100 %", "Ctrl+0"),
    ("Zoom", "Ctrl+rueda"),
    ("Seleccionar", "Mayús+flechas"),
    ("Saltar palabra", "Ctrl+← / →"),
];

fn matches(text: &str, range: Range<usize>, q: &str, case: bool, whole: bool) -> Vec<Range<usize>> {
    if q.is_empty() || q.contains(['\r', '\n']) {
        return vec![];
    }
    let mut pattern = regex::escape(q);
    if whole {
        pattern = format!(r"\b{pattern}\b")
    }
    let Ok(re) = regex::RegexBuilder::new(&pattern)
        .case_insensitive(!case)
        .build()
    else {
        return vec![];
    };
    let mut hits = vec![];
    let mut start = range.start;
    while let Some(hit) = re.find_at(text, start) {
        if hit.end() > range.end {
            break;
        }
        start = hit.end();
        hits.push(hit.range());
    }
    hits
}
