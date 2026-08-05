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
fn replace_hits(s: &mut State, hits: &[Range<usize>], v: &str) {
    // Entry fields are single-line. Rebuild the runs once, preserving paragraphs
    // and shifting the anchors of unmodified pictures along with their text.
    let Some(first) = hits.first() else { return };
    let old = &s.doc;
    let mut out = Doc {
        paras: old.paras.clone(),
        paper: old.paper.clone(),
        header: old.header.clone(),
        footer: old.footer.clone(),
        number: old.number,
        language: old.language.clone(),
        warnings: old.warnings.clone(),
        ..Default::default()
    };
    let mut start = 0;
    for r in hits
        .iter()
        .cloned()
        .chain(std::iter::once(old.text.len()..old.text.len()))
    {
        let at = out.text.len();
        out.images.extend(
            old.images
                .range(start..r.start)
                .map(|(&i, im)| (at + (i - start), im.clone())),
        );
        for (span, font) in old.runs(start..r.start) {
            out.append(&old.text[span], font);
        }
        if !r.is_empty()
            && let Some((_, font)) = old.runs(r.clone()).next()
        {
            out.append(v, font);
        }
        start = r.end;
    }
    s.doc = Rc::new(out);
    s.go(first.start + v.len(), false);
}

impl Ui {
    pub fn search(self: &Rc<Self>) {
        let (w, b) = self.dialog("Buscar y reemplazar");
        let q = gtk::Entry::builder()
            .placeholder_text("Buscar")
            .activates_default(true)
            .build();
        let v = gtk::Entry::builder()
            .placeholder_text("Reemplazar por")
            .build();
        b.append(&q);
        b.append(&v);
        let case = gtk::CheckButton::with_label("Distinguir mayúsculas");
        let whole = gtk::CheckButton::with_label("Palabra completa");
        let only = gtk::CheckButton::with_label("Solo en la selección inicial");
        let scope = Rc::new(RefCell::new(self.e.borrow().now.selection()));
        only.set_sensitive(!scope.borrow().is_empty());
        for c in [&case, &whole, &only] {
            b.append(c)
        }
        let info = label("", "dim-label");
        b.append(&info);
        let weak = Rc::downgrade(self);
        let find = Rc::new({
            let (q, whole, case, only, scope) = (
                q.downgrade(),
                whole.downgrade(),
                case.downgrade(),
                only.downgrade(),
                scope.clone(),
            );
            move || {
                let (Some(u), Some(q), Some(whole), Some(case), Some(only)) = (
                    weak.upgrade(),
                    q.upgrade(),
                    whole.upgrade(),
                    case.upgrade(),
                    only.upgrade(),
                ) else {
                    return vec![];
                };
                let e = u.e.borrow();
                let text = &e.now.doc.text;
                matches(
                    text,
                    if only.is_active() {
                        scope.borrow().clone()
                    } else {
                        0..text.len()
                    },
                    &q.text(),
                    case.is_active(),
                    whole.is_active(),
                )
            }
        });
        let refresh = Rc::new({
            let find = find.clone();
            let info = info.clone();
            move || info.set_text(&format!("{} coincidencias", find().len()))
        });
        q.connect_changed({
            let r = refresh.clone();
            move |_| r()
        });
        for c in [&case, &whole, &only] {
            let r = refresh.clone();
            c.connect_toggled(move |_| r());
        }
        for name in ["Buscar siguiente", "Reemplazar", "Reemplazar todo"] {
            let (find, v, info, scope, only, refresh) = (
                find.clone(),
                v.clone(),
                info.clone(),
                scope.clone(),
                only.clone(),
                refresh.clone(),
            );
            let action = button(self, name, "", move |u| {
                let hits = find();
                if hits.is_empty() {
                    info.set_text("Sin resultados");
                    return;
                }
                let selection = u.e.borrow().now.selection();
                if name == "Buscar siguiente"
                    || (name == "Reemplazar" && !hits.contains(&selection))
                {
                    let i = hits
                        .iter()
                        .position(|r| r.start >= selection.end)
                        .unwrap_or(0);
                    u.go(hits[i].start, false);
                    u.go(hits[i].end, true);
                    info.set_text(&format!("{} de {}", i + 1, hits.len()));
                    return;
                }
                let hits = if name == "Reemplazar" {
                    vec![selection]
                } else {
                    hits
                };
                let value = v.text().replace(['\n', '\r'], " ");
                if hits.len().saturating_mul(value.len()) > 4_000_000 {
                    info.set_text("El reemplazo es demasiado grande");
                    return;
                }
                u.change(false, |s| replace_hits(s, &hits, &value));
                if only.is_active() {
                    let mut r = scope.borrow_mut();
                    r.end = r.end - hits.iter().map(Range::len).sum::<usize>()
                        + hits.len() * value.len();
                } else {
                    only.set_sensitive(false);
                }
                refresh();
                info.set_text(&format!(
                    "{} reemplazos · {} coincidencias restantes",
                    hits.len(),
                    find().len()
                ));
            });
            if name == "Buscar siguiente" {
                action.remove_css_class("flat");
                action.add_css_class("suggested-action");
                w.set_default_widget(Some(&action))
            }
            b.append(&action);
        }
        w.present();
        q.grab_focus();
    }
    pub fn shortcuts(self: &Rc<Self>) {
        let (w, b) = self.dialog("Atajos de teclado");
        let q = gtk::SearchEntry::new();
        q.set_placeholder_text(Some("Buscar acción o tecla"));
        b.append(&q);
        let list = Row::new(Vertical, 8);
        let mut rows = vec![];
        for &(key, shortcut) in KEYS {
            let row = Row::new(Horizontal, 22);
            let name = label(key, "body");
            name.set_hexpand(true);
            row.append(&name);
            row.append(&label(shortcut, "dim-label"));
            list.append(&row);
            rows.push((format!("{key} {shortcut}").to_lowercase(), row));
        }
        q.connect_search_changed(move |q| {
            let t = q.text().to_lowercase();
            for (k, r) in &rows {
                r.set_visible(k.contains(&t))
            }
        });
        b.append(
            &ScrolledWindow::builder()
                .min_content_height(340)
                .min_content_width(385)
                .child(&list)
                .build(),
        );
        w.present();
        q.grab_focus();
    }
}
