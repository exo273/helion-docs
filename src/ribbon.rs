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
    pub fn ribbon(self: &Rc<Self>, root: &Row) {
        const TABS: &[(&str, &[&str])] = &[
            (
                "Inicio",
                &[
                    "Pegar",
                    "Copiar",
                    "Cortar",
                    "|",
                    "Fuente",
                    "Tamaño",
                    "Negrita",
                    "Cursiva",
                    "Subrayado",
                    "Tachado",
                    "Color",
                    "Resaltado",
                    "|",
                    "Izquierda",
                    "Centrar",
                    "Derecha",
                    "Justificar",
                    "Viñetas",
                    "Numeración",
                    "|",
                    "Estilos",
                    "Buscar",
                ],
            ),
            (
                "Insertar",
                &[
                    "Salto de página",
                    "Tabla",
                    "Imagen",
                    "|",
                    "Encabezado y pie",
                    "Número de página",
                    "Fecha",
                    "Símbolos",
                ],
            ),
            (
                "Formato",
                &[
                    "Estilos",
                    "Normal",
                    "Título 1",
                    "Título 2",
                    "Título 3",
                    "|",
                    "Fuente",
                    "Tamaño",
                    "Color",
                    "Resaltado",
                    "Quitar resaltado",
                    "Limpiar formato",
                ],
            ),
            (
                "Disposición",
                &[
                    "Papel",
                    "Orientación",
                    "Márgenes",
                    "Personalizar",
                    "|",
                    "Salto de página",
                    "|",
                    "Menos sangría",
                    "Más sangría",
                    "Interlineado",
                ],
            ),
            (
                "Tabla",
                &[
                    "Tabla",
                    "Añadir fila",
                    "Añadir columna",
                    "Convertir en texto",
                ],
            ),
            (
                "Revisar",
                &[
                    "Buscar",
                    "Recuento",
                    "Seleccionar todo",
                    "|",
                    "Deshacer",
                    "Rehacer",
                ],
            ),
            (
                "Vista",
                &[
                    "Páginas",
                    "Ajustar ancho",
                    "Página completa",
                    "100 %",
                    "Acercar",
                    "Alejar",
                    "|",
                    "Claro",
                    "Oscuro",
                    "Sistema",
                ],
            ),
            (
                "Archivo",
                &[
                    "Nuevo",
                    "Abrir",
                    "Guardar",
                    "Guardar como",
                    "Exportar PDF",
                    "Imprimir",
                    "|",
                    "Recuperar",
                    "Bienvenida",
                    "Ayuda",
                    "Cerrar",
                ],
            ),
        ];
        let tabs = Row::new(Horizontal, 2);
        tabs.add_css_class("tabs");
        root.append(&arrows(&bar_scroll(&tabs)));
        self.tools.add_css_class("ribbon");
        let strip = bar_scroll(&self.tools);
        strip.add_css_class("toolstrip");
        root.append(&arrows(&strip));
        let mut first = None;
        for &(name, actions) in TABS {
            let t = gtk::ToggleButton::with_label(name);
            t.add_css_class("flat");
            t.set_focus_on_click(false);
            t.set_group(first.as_ref());
            first.get_or_insert_with(|| t.clone());
            tabs.append(&t);
            let weak = Rc::downgrade(self);
            let scroll = strip.downgrade();
            t.connect_toggled(move |t| {
                if t.is_active()
                    && let Some(u) = weak.upgrade()
                {
                    while let Some(w) = u.tools.first_child() {
                        u.tools.remove(&w)
                    }
                    for &key in actions {
                        if key == "|" {
                            u.tools.append(&gtk::Separator::new(Vertical));
                            continue;
                        }
                        let icon = match key {
                            "Pegar" => "edit-paste-symbolic",
                            "Copiar" => "edit-copy-symbolic",
                            "Cortar" => "edit-cut-symbolic",
                            "Negrita" => "format-text-bold-symbolic",
                            "Cursiva" => "format-text-italic-symbolic",
                            "Subrayado" => "format-text-underline-symbolic",
                            "Tachado" => "format-text-strikethrough-symbolic",
                            "Izquierda" => "format-justify-left-symbolic",
                            "Derecha" => "format-justify-right-symbolic",
                            "Centrar" => "format-justify-center-symbolic",
                            "Justificar" => "format-justify-fill-symbolic",
                            "Viñetas" => "view-list-bullet-symbolic",
                            "Numeración" => "view-list-ordered-symbolic",
                            _ => "",
                        };
                        let b = u.action(key, icon);
                        u.tools.append(&b)
                    }
                    u.update_format(&u.e.borrow());
                    if let Some(s) = scroll.upgrade() {
                        s.hadjustment().set_value(0.)
                    }
                }
            });
            if name == "Inicio" {
                t.set_active(true)
            }
        }
    }
    fn dialog(&self, title: &str) -> (gtk::Window, Row) {
        let w = gtk::Window::builder()
            .title(title)
            .transient_for(&self.win)
            .modal(true)
            .default_width(365)
            .build();
        let body = Row::new(Vertical, 10);
        body.add_css_class("options");
        w.set_child(Some(&body));
        let k = gtk::EventControllerKey::new();
        let weak = w.downgrade();
        k.connect_key_pressed(move |_, key, _, _| {
            if key == gdk::Key::Escape
                && let Some(w) = weak.upgrade()
            {
                w.close();
                glib::Propagation::Stop
            } else {
                glib::Propagation::Proceed
            }
        });
        w.add_controller(k);
        (w, body)
    }
    fn apply(
        self: &Rc<Self>,
        w: &gtk::Window,
        body: &Row,
        f: impl Fn(&Rc<Self>) -> bool + 'static,
    ) {
        let weak = w.downgrade();
        let b = button(self, "Aplicar", "", move |u| {
            if f(u)
                && let Some(w) = weak.upgrade()
            {
                w.close()
            }
        });
        b.remove_css_class("flat");
        b.add_css_class("suggested-action");
        body.append(&b);
        w.set_default_widget(Some(&b));
        w.present()
    }
}
