use super::*;
pub fn theme(k: &str) {
    adw::StyleManager::default().set_color_scheme(match k {
        "Claro" => adw::ColorScheme::ForceLight,
        "Oscuro" => adw::ColorScheme::ForceDark,
        _ => adw::ColorScheme::Default,
    })
}
impl Ui {
    pub fn action(self: &Rc<Self>, key: &'static str, icon: &str) -> Button {
        button(self, key, icon, move |u| u.command(key))
    }
    pub fn update_format(&self, e: &Editor) {
        let f = e.now.font();
        let p = &e.now.doc.paras[e.now.doc.index(e.now.pos)];
        let mut next = self.tools.first_child();
        while let Some(w) = next {
            next = w.next_sibling();
            let Ok(b) = w.downcast::<Button>() else {
                continue;
            };
            let active = match b.tooltip_text().as_deref().unwrap_or("") {
                "Negrita" => f.bold,
                "Cursiva" => f.italic,
                "Subrayado" => f.underline,
                "Tachado" => f.strike,
                "Resaltado" => f.mark.is_some(),
                "Viñetas" => p.list == 1,
                "Numeración" => p.list == 2,
                "Izquierda" => p.align == 0,
                "Centrar" => p.align == 1,
                "Derecha" => p.align == 2,
                "Justificar" => p.align == 3,
                "Fuente" => {
                    b.set_label(&format!("{}  ▾", f.family));
                    if let Some(l) = b.child().and_then(|c| c.downcast::<Label>().ok()) {
                        l.set_ellipsize(gtk::pango::EllipsizeMode::End);
                        l.set_max_width_chars(17)
                    }
                    false
                }
                "Tamaño" => {
                    b.set_label(&format!("{}  ▾", f.size));
                    false
                }
                "Papel" => {
                    b.set_label(&format!("{}  ▾", e.book.paper.name()));
                    false
                }
                "Número de página" => e.now.doc.number,
                _ => false,
            };
            if active {
                b.add_css_class("chosen")
            } else {
                b.remove_css_class("chosen")
            }
        }
    }
}
