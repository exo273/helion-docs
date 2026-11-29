use super::*;
use gdk::{Key as K, ModifierType as M};
use std::ops::Range;
use unicode_segmentation::UnicodeSegmentation;
const C: u8 = 1;
const S: u8 = 2;
const A: u8 = 4;
// Exact modifiers keep unrelated combinations out of the editor.
const KEYS: &[(u8, K, &str)] = &[
    (C, K::n, "Nuevo"),
    (C, K::o, "Abrir"),
    (C, K::s, "Guardar"),
    (0, K::F12, "Guardar como"),
    (C, K::p, "Imprimir"),
    (C, K::w, "Cerrar"),
    (C, K::F4, "Cerrar"),
    (C, K::F12, "Abrir"),
    (S, K::F12, "Guardar"),
    (C | S, K::F12, "Imprimir"),
    (C, K::f, "Buscar"),
    (C, K::h, "Buscar"),
    (C, K::g, "Ir a página"),
    (0, K::F5, "Ir a página"),
    (C, K::z, "Deshacer"),
    (C, K::y, "Rehacer"),
    (C | S, K::z, "Rehacer"),
    (C, K::a, "Seleccionar todo"),
    (C, K::c, "Copiar"),
    (C, K::x, "Cortar"),
    (C, K::v, "Pegar"),
    (C | S, K::v, "Pegar sin formato"),
    (C, K::Insert, "Copiar"),
    (S, K::Insert, "Pegar"),
    (S, K::Delete, "Cortar"),
    (C | A, K::c, "Copiar formato"),
    (C | A, K::v, "Pegar formato"),
    (C, K::b, "Negrita"),
    (C, K::i, "Cursiva"),
    (C, K::u, "Subrayado"),
    (C | S, K::w, "Subrayar palabras"),
    (C | S, K::d, "Subrayado doble"),
    (C | S, K::k, "Versalitas"),
    (C | S, K::minus, "Subíndice"),
    (C | S, K::plus, "Superíndice"),
    (C, K::k, "Enlace"),
    (C, K::d, "Fuente"),
    (C | S, K::f, "Fuente"),
    (C | S, K::p, "Tamaño"),
    (C, K::bracketright, "+1 pt"),
    (C, K::bracketleft, "−1 pt"),
    (C | S, K::greater, "Aumentar fuente"),
    (C | S, K::less, "Reducir fuente"),
    (S, K::F3, "Cambiar mayúsculas"),
    (C | S, K::a, "MAYÚSCULAS"),
    (C, K::space, "Limpiar formato"),
    (C, K::l, "Izquierda"),
    (C, K::e, "Centrar"),
    (C, K::r, "Derecha"),
    (C, K::j, "Justificar"),
    (C, K::m, "Más sangría"),
    (C | S, K::m, "Menos sangría"),
    (C, K::t, "Sangría francesa"),
    (C | S, K::t, "Reducir sangría francesa"),
    (C, K::q, "Restablecer párrafo"),
    (C, K::_1, "Sencillo"),
    (C, K::_2, "Doble"),
    (C, K::_5, "1,5 líneas"),
    (C | S, K::l, "Viñetas"),
    (C | S, K::n, "Normal"),
    (C | A, K::_1, "Título 1"),
    (C | A, K::_2, "Título 2"),
    (C | A, K::_3, "Título 3"),
    (C | S, K::s, "Estilos"),
    (C | S | A, K::s, "Estilos"),
    (C | S, K::_8, "Marcas ¶"),
    (C, K::Return, "Salto de página"),
    (A | S, K::d, "Fecha"),
    (A | S, K::t, "Hora"),
    (C | A, K::m, "Comentar"),
    (C | S, K::e, "Control de cambios"),
    (C | S, K::g, "Recuento"),
    (C | A, K::f, "Nota al pie"),
    (C | A, K::d, "Nota al final"),
    (C | S, K::F5, "Marcador"),
    (0, K::F9, "Actualizar · F9"),
    (0, K::F11, "Campo siguiente"),
    (S, K::F11, "Campo anterior"),
    (C | S, K::space, "Espacio inseparable"),
    (C | A, K::minus, "Guion opcional"),
    (A | S, K::minus, "‑"),
    (C, K::KP_Subtract, "–"),
    (C | A, K::KP_Subtract, "—"),
    (C | A, K::period, "…"),
    (C | A, K::r, "®"),
    (C | A, K::t, "™"),
    (A, K::x, "Unicode"),
    (0, K::F7, "Ortografía"),
    (0, K::F1, "Ayuda"),
    (A, K::F1, "Campo siguiente"),
    (A | S, K::F1, "Campo anterior"),
    (S, K::F1, "Formato actual"),
    (C | A, K::F2, "Abrir"),
    (A | S, K::F2, "Guardar"),
    (C | A, K::o, "Esquema"),
    (C | A, K::p, "Diseño de impresión"),
    (A | S, K::Left, "Subir nivel"),
    (A | S, K::Right, "Bajar nivel"),
    (A | S, K::Up, "Mover arriba"),
    (A | S, K::Down, "Mover abajo"),
    (S, K::F5, "Edición anterior"),
    (C | A, K::z, "Edición anterior"),
    (0, K::F2, "Mover selección"),
    (S, K::F2, "Copiar selección"),
    (C, K::Tab, "Tabulación"),
    (0, K::F4, "Repetir formato"),
    (C | S | A, K::question, "¿"),
    (C | S | A, K::exclam, "¡"),
    (C, K::apostrophe, "á é í ó ú ð"),
    (C, K::grave, "à è ì ò ù"),
    (C | S, K::asciicircum, "â ê î ô û"),
    (C | S, K::asciitilde, "ã ñ õ"),
    (C | S, K::colon, "ä ë ï ö ü ÿ"),
    (C | S, K::at, "å"),
    (C | S, K::ampersand, "æ œ ß"),
    (C, K::comma, "ç"),
    (C, K::slash, "ø"),
    (C | S | A, K::l, "Idioma de la interfaz"),
    (C, K::plus, "Acercar"),
    (C, K::minus, "Alejar"),
    (C, K::_0, "100 %"),
    (C, K::F1, "Cinta"),
    (C, K::F10, "Maximizar"),
    (C, K::F6, "Documento siguiente"),
    (C | S, K::F6, "Documento anterior"),
    (S, K::F10, "Menú contextual"),
    (0, K::Menu, "Menú contextual"),
    (A, K::h, "Inicio"),
    (A, K::n, "Insertar"),
    (A, K::f, "Archivo"),
    (A, K::p, "Disposición"),
    (A, K::g, "Formato"),
    (A, K::r, "Revisar"),
    (A, K::s, "Referencias"),
    (A, K::w, "Vista"),
];
fn accel(m: u8, k: K) -> String {
    let mut flags = M::empty();
    for (bit, flag) in [(C, M::CONTROL_MASK), (S, M::SHIFT_MASK), (A, M::ALT_MASK)] {
        if m & bit != 0 {
            flags |= flag
        }
    }
    gtk::accelerator_get_label(k, flags).to_string()
}
pub fn hint(key: &str) -> Option<String> {
    KEYS.iter()
        .find(|b| b.2 == key)
        .map(|&(m, k, _)| accel(m, k))
}
pub fn help_rows() -> Vec<(&'static str, String)> {
    let mut out = Vec::<(&str, String)>::new();
    for &(m, k, name) in KEYS {
        let mut label = accel(m, k);
        if let Some(letters) = letters(name) {
            label.push_str("  →  ");
            label.push_str(letters)
        }
        if let Some((_, v)) = out.iter_mut().find(|v| v.0 == name) {
            v.push_str(" / ");
            v.push_str(&label)
        } else {
            out.push((name, label))
        }
    }
    out.extend(
        review::KEYS
            .iter()
            .map(|&(name, key)| (name, key.to_owned())),
    );
    out
}
fn lookup(k: K, m: M) -> Option<&'static str> {
    let bits = u8::from(m.contains(M::CONTROL_MASK))
        | (2 * u8::from(m.contains(M::SHIFT_MASK)))
        | (4 * u8::from(m.contains(M::ALT_MASK)));
    let k = match (bits, k.to_lower()) {
        (C, K::KP_Add | K::equal) => K::plus,
        (C, K::KP_Enter) => K::Return,
        (3, K::asterisk | K::parenleft) => K::_8,
        (3, K::period) => K::greater,
        (3, K::comma) => K::less,
        (3, K::underscore) => K::minus,
        (3, K::equal) => K::plus,
        (6, K::underscore) => K::minus,
        (_, key) => key,
    };
    KEYS.iter().find(|v| v.0 == bits && v.1 == k).map(|v| v.2)
}
thread_local! {static FORMAT:RefCell<Option<Font>>=const{RefCell::new(None)};}
fn word(s: &State) -> Range<usize> {
    let sel = s.selection();
    if !sel.is_empty() {
        return sel;
    }
    s.doc
        .text
        .unicode_word_indices()
        .find(|(a, t)| *a <= s.pos && *a + t.len() >= s.pos)
        .map_or(sel, |(a, t)| a..a + t.len())
}
fn case(s: &mut State, upper: bool) {
    let r = word(s);
    let t = &s.doc.text[r.clone()];
    let caps = t.chars().any(char::is_uppercase);
    let lower = t.chars().any(char::is_lowercase);
    let mut first = true;
    let mut edits = vec![];
    let mut end = r.end;
    for (range, font) in s.doc.runs(r.clone()) {
        if font.field.is_some() {
            continue;
        }
        for (off, part) in s.doc.text[range.clone()].split_word_bound_indices() {
            if !part.chars().any(char::is_alphabetic) {
                continue;
            }
            let next = if upper || (caps && lower) {
                part.to_uppercase()
            } else if caps || !first {
                part.to_lowercase()
            } else {
                let mut chars = part.chars();
                chars.next().unwrap().to_uppercase().to_string() + &chars.as_str().to_lowercase()
            };
            first = false;
            if next != part {
                let at = range.start + off;
                end = end - part.len() + next.len();
                edits.push((at..at + part.len(), next, font.clone()))
            }
        }
    }
    for (range, text, font) in edits.into_iter().rev() {
        s.doc().revised_replace(range, &text, &font)
    }
    s.go(r.start, false);
    s.go(end, true)
}
fn unicode(s: &mut State) {
    let mut r = s.selection();
    if r.is_empty() {
        let t = &s.doc.text[..s.pos];
        let n = t
            .bytes()
            .rev()
            .take(6)
            .take_while(u8::is_ascii_hexdigit)
            .count();
        r.start = if n > 0 { s.pos - n } else { s.doc.prev(s.pos) };
    }
    let text = &s.doc.text[r.clone()];
    let replacement = if let Ok(code) = u32::from_str_radix(text, 16)
        && let Some(c) = char::from_u32(code).filter(|c| !c.is_control() && *c != '\u{fffc}')
    {
        c.to_string()
    } else if text.chars().count() == 1 && text != "\u{fffc}" && !text.contains(char::is_control) {
        format!("{:04X}", text.chars().next().unwrap() as u32)
    } else {
        return;
    };
    s.anchor = r.start;
    s.pos = r.end;
    s.replace(&replacement)
}
impl Ui {
    fn jump(self: &Rc<Self>) {
        let (w, b) = self.dialog("Ir a página");
        let e = self.e.borrow();
        let spin = gtk::SpinButton::with_range(1., e.book.len() as f64, 1.);
        spin.set_value((e.page() + 1) as f64);
        drop(e);
        b.append(&spin);
        self.apply(&w, &b, move |u| {
            spin.update();
            let pos = u.e.borrow().book.start(spin.value_as_int() as usize - 1);
            u.go(pos, false);
            true
        })
    }
}
