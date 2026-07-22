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
    fn paper(self: &Rc<Self>, key: &str) {
        let (w, body) = self.dialog(key);
        let p = self.e.borrow().book.paper.clone();
        if key == "Papel" || key == "Márgenes" || key == "Orientación" {
            let grid = gtk::Grid::builder()
                .column_spacing(8)
                .row_spacing(8)
                .column_homogeneous(true)
                .build();
            let mut choices: Vec<(String, Paper)> = vec![];
            if key == "Papel" {
                for &(name, x, y) in PAPERS {
                    let mut v = p.clone();
                    (v.w, v.h) = if p.w > p.h {
                        (pt(y), pt(x))
                    } else {
                        (pt(x), pt(y))
                    };
                    choices.push((name.into(), v))
                }
            } else if key == "Márgenes" {
                for (n, m) in [
                    ("Normal", 25.4),
                    ("Estrecho", 12.7),
                    ("Moderado", 19.05),
                    ("Amplio", 32.),
                ] {
                    let mut v = p.clone();
                    v.margins = [pt(m); 4];
                    choices.push((format!("{n} · {m} mm"), v))
                }
            } else {
                for (n, land) in [("Vertical", false), ("Horizontal", true)] {
                    let mut v = p.clone();
                    if (v.w > v.h) != land {
                        std::mem::swap(&mut v.w, &mut v.h)
                    }
                    choices.push((n.into(), v))
                }
            }
            for (i, (name, v)) in choices.into_iter().enumerate() {
                let weak = w.downgrade();
                let paper = v.clone();
                let b = button(self, &name, "", move |u| {
                    if !paper.valid() {
                        u.error("Reduce los márgenes primero.");
                        return;
                    }
                    u.change(false, |s| s.doc().paper = paper.clone());
                    if let Some(w) = weak.upgrade() {
                        w.close()
                    }
                });
                let col = Row::new(Vertical, 4);
                let pic = DrawingArea::builder()
                    .content_width(128)
                    .content_height(86)
                    .build();
                let title = Label::new(Some(&name));
                title.add_css_class("heading");
                col.append(&pic);
                col.append(&title);
                if key != "Márgenes" {
                    let dim = Label::new(Some(&format!("{:.1} × {:.1} mm", mm(v.w), mm(v.h))));
                    dim.add_css_class("caption");
                    col.append(&dim)
                }
                if v.name() == p.name() && (v.w > v.h) == (p.w > p.h) && v.margins == p.margins {
                    b.add_css_class("chosen")
                }
                pic.set_draw_func(move |_, c, a, b| {
                    let k = 78. / v.w.max(v.h);
                    let (w, h) = (v.w * k, v.h * k);
                    c.translate((a as f64 - w) / 2., (b as f64 - h) / 2.);
                    c.set_source_rgb(1., 1., 1.);
                    c.rectangle(0., 0., w, h);
                    let _ = c.fill_preserve();
                    c.set_source_rgb(0.42, 0.58, 0.84);
                    c.set_line_width(1.);
                    let _ = c.stroke();
                    let [l, t, r, bot] = v.margins.map(|x| x * k);
                    c.set_source_rgb(0.83, 0.9, 1.);
                    c.rectangle(l, t, w - l - r, h - t - bot);
                    let _ = c.fill();
                    c.set_source_rgb(0.32, 0.5, 0.78);
                    for i in 0..((h - t - bot) / 5.) as i32 {
                        c.rectangle(l + 2., t + 2. + 5. * i as f64, (w - l - r - 4.).max(0.), 1.);
                        let _ = c.fill();
                    }
                });
                b.set_child(Some(&col));
                b.add_css_class("tile");
                let cols = if key == "Papel" { 3 } else { 2 };
                grid.attach(&b, i as i32 % cols, i as i32 / cols, 1, 1)
            }
            body.append(&grid);
            w.present();
            return;
        }
        let [l, t, r, b] = p.margins;
        let controls = [
            ("Ancho", p.w),
            ("Alto", p.h),
            ("Izquierdo", l),
            ("Superior", t),
            ("Derecho", r),
            ("Inferior", b),
        ]
        .map(|(name, x)| spin(&body, &format!("{name} (mm)"), mm(x), 0., 700., 0.1));
        self.apply(&w, &body, move |u| {
            let [w, h, l, t, r, b] = std::array::from_fn(|i| pt(controls[i].value()));
            let p = Paper {
                w,
                h,
                margins: [l, t, r, b],
            };
            if !p.valid() {
                u.error("Revisa el tamaño de la hoja y deja espacio para el texto.");
                return false;
            }
            u.change(false, |s| s.doc().paper = p);
            true
        })
    }
    fn search(self: &Rc<Self>) {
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
        let info = label("Se distinguen mayúsculas y minúsculas", "dim-label");
        b.append(&info);
        for name in ["Buscar siguiente", "Reemplazar", "Reemplazar todo"] {
            let (q, v, info) = (q.clone(), v.clone(), info.clone());
            let button = button(self, name, "", move |u| {
                let q = q.text().to_string();
                if q.is_empty() {
                    return;
                }
                let v = v.text().to_string();
                let e = u.e.borrow();
                let text = &e.now.doc.text;
                let r = e.now.selection();
                if name == "Reemplazar todo" {
                    let ids = text.match_indices(&q).map(|(i, _)| i).collect::<Vec<_>>();
                    drop(e);
                    info.set_text(&format!("{} coincidencias", ids.len()));
                    u.change(false, |s| {
                        for i in ids.into_iter().rev() {
                            s.go(i, false);
                            s.go(i + q.len(), true);
                            s.replace(&v)
                        }
                    });
                    return;
                }
                if name == "Reemplazar" && text[r.clone()] == q {
                    drop(e);
                    u.change(false, |s| s.replace(&v));
                    return;
                }
                let hit = text[r.end..]
                    .find(&q)
                    .map(|i| r.end + i)
                    .or_else(|| text.find(&q));
                drop(e);
                if let Some(i) = hit {
                    u.go(i, false);
                    u.go(i + q.len(), true);
                    info.set_text("Coincidencia seleccionada")
                } else {
                    info.set_text("Sin resultados")
                }
            });
            if name == "Buscar siguiente" {
                button.add_css_class("suggested-action");
                button.remove_css_class("flat");
                w.set_default_widget(Some(&button))
            }
            b.append(&button)
        }
        w.present()
    }
    fn color(self: &Rc<Self>, highlight: bool) {
        let u = self.clone();
        glib::spawn_future_local(async move {
            let chooser = gtk::ColorDialog::builder().with_alpha(false).build();
            if let Ok(v) = chooser.choose_rgba_future(Some(&u.win), None).await {
                let n = |v: f32| (v * 255.).round() as u32;
                let c = n(v.red()) << 16 | n(v.green()) << 8 | n(v.blue());
                u.change(false, |s| {
                    s.format(|f| {
                        if highlight {
                            f.mark = Some(c)
                        } else {
                            f.ink = c
                        }
                    })
                })
            }
        });
    }
    fn font(self: &Rc<Self>) {
        let u = self.clone();
        glib::spawn_future_local(async move {
            let f = u.e.borrow().now.font();
            let mut desc = gtk::pango::FontDescription::new();
            desc.set_family(&f.family);
            if f.bold {
                desc.set_weight(gtk::pango::Weight::Bold)
            }
            if f.italic {
                desc.set_style(gtk::pango::Style::Italic)
            }
            desc.set_size((f.size * 1024.) as i32);
            if let Ok(v) = gtk::FontDialog::new()
                .choose_font_future(Some(&u.win), Some(&desc))
                .await
            {
                u.change(false, |s| {
                    s.format(|f| {
                        if let Some(family) = v.family() {
                            f.family = family.into()
                        }
                        f.size = (v.size() as f64 / 1024.).clamp(4., 180.);
                        f.bold = v.weight() >= gtk::pango::Weight::Bold;
                        f.italic = v.style() != gtk::pango::Style::Normal
                    })
                })
            }
        });
    }
    pub fn command(self: &Rc<Self>, key: &str) {
        match key {
            "Nuevo" => {
                build(&self.app(), Doc::default(), None);
            }
            "Bienvenida" => {
                build(&self.app(), sample::example(), None);
            }
            "Abrir" | "Imagen" | "Recuperar" => self.open(key == "Imagen", key == "Recuperar"),
            "Guardar" | "Guardar como" | "Exportar PDF" => {
                self.save(key != "Guardar", key == "Exportar PDF", false)
            }
            "Cerrar" => self.win.close(),
            "Imprimir" => self.print(),
            "Buscar" => self.search(),
            "Deshacer" | "Rehacer" => {
                self.e.borrow_mut().history(key == "Rehacer");
                self.rev.set(self.rev.get() + 1);
                self.sync(true)
            }
            "Pegar" | "Copiar" | "Cortar" => self.clipboard(key),
            "Seleccionar todo" => {
                let n = self.e.borrow().now.doc.text.len();
                self.go(0, false);
                self.go(n, true)
            }
            "Fuente" => self.font(),
            "Color" | "Resaltado" => self.color(key == "Resaltado"),
            "Tamaño" => {
                let (w, b) = self.dialog(key);
                let size = spin(&b, "Puntos", self.e.borrow().now.font().size, 4., 180., 0.5);
                self.apply(&w, &b, move |u| {
                    u.change(false, |s| s.format(|f| f.size = size.value()));
                    true
                })
            }
            "Negrita" | "Cursiva" | "Subrayado" | "Tachado" | "Quitar resaltado"
            | "Limpiar formato" => self.change(false, |s| {
                let v = s.font();
                s.format(|f| match key {
                    "Negrita" => f.bold = !v.bold,
                    "Cursiva" => f.italic = !v.italic,
                    "Subrayado" => f.underline = !v.underline,
                    "Tachado" => f.strike = !v.strike,
                    "Quitar resaltado" => f.mark = None,
                    _ => *f = Font::default(),
                })
            }),
            "Viñetas" | "Numeración" => self.change(false, |s| {
                let k = if key == "Viñetas" { 1 } else { 2 };
                let n = if s.doc.paras[s.doc.index(s.pos)].list == k {
                    0
                } else {
                    k
                };
                s.paras(|p| p.list = n)
            }),
            "Izquierda" | "Centrar" | "Derecha" | "Justificar" => self.change(false, |s| {
                s.paras(|p| {
                    p.align = match key {
                        "Centrar" => 1,
                        "Derecha" => 2,
                        "Justificar" => 3,
                        _ => 0,
                    }
                })
            }),
            "Más sangría" | "Menos sangría" => self.change(false, |s| {
                s.paras(|p| {
                    p.indent =
                        (p.indent + if key == "Más sangría" { 18. } else { -18. }).clamp(0., 250.)
                })
            }),
            "Sencillo" | "1,5 líneas" | "Doble" | "1,15 líneas" => self.change(false, |s| {
                s.paras(|p| {
                    p.line = match key {
                        "Sencillo" => 1.,
                        "Doble" => 2.,
                        "1,5 líneas" => 1.5,
                        _ => 1.15,
                    }
                })
            }),
            "Estilos" | "Interlineado" | "Símbolos" => {
                let (w, b) = self.dialog(key);
                let names: &[&str] = match key {
                    "Estilos" => &["Normal", "Título 1", "Título 2", "Título 3"],
                    "Interlineado" => &["Sencillo", "1,15 líneas", "1,5 líneas", "Doble"],
                    _ => &[
                        "§", "¶", "©", "®", "™", "€", "£", "¥", "±", "≠", "≈", "≤", "≥", "→", "←",
                        "↔", "✓", "•", "…", "—", "«", "»", "°", "∞",
                    ],
                };
                let grid = gtk::Grid::builder()
                    .row_spacing(6)
                    .column_spacing(6)
                    .column_homogeneous(true)
                    .build();
                let cols = if key == "Símbolos" { 6 } else { 1 };
                for (i, &name) in names.iter().enumerate() {
                    let weak = w.downgrade();
                    let btn = button(self, name, "", move |u| {
                        if cols == 6 {
                            u.change(false, |s| s.replace(name))
                        } else {
                            u.command(name)
                        }
                        if let Some(w) = weak.upgrade() {
                            w.close()
                        }
                    });
                    btn.add_css_class("tile");
                    if key == "Estilos" && i > 0 {
                        btn.add_css_class(&format!("title-{i}"))
                    }
                    grid.attach(&btn, i as i32 % cols, i as i32 / cols, 1, 1)
                }
                b.append(&grid);
                w.present()
            }
            "Normal" | "Título 1" | "Título 2" | "Título 3" => self.change(false, |s| {
                s.style(match key {
                    "Título 1" => 1,
                    "Título 2" => 2,
                    "Título 3" => 3,
                    _ => 0,
                })
            }),
            "Salto de página" => self.change(false, |s| s.enter(true)),
            "Fecha" => {
                if let Ok(dt) = glib::DateTime::now_local()
                    && let Ok(t) = dt.format("%d/%m/%Y")
                {
                    self.change(false, |s| s.replace(&t))
                }
            }
            "Encabezado y pie" => {
                let (w, b) = self.dialog(key);
                let e = self.e.borrow();
                let d = &e.now.doc;
                let header = gtk::Entry::builder()
                    .text(&d.header)
                    .placeholder_text("Encabezado")
                    .build();
                let footer = gtk::Entry::builder()
                    .text(&d.footer)
                    .placeholder_text("Pie de página")
                    .build();
                let num = gtk::CheckButton::with_label("Número de página");
                num.set_active(d.number);
                drop(e);
                b.append(&header);
                b.append(&footer);
                b.append(&num);
                self.apply(&w, &b, move |u| {
                    u.change(false, |s| {
                        let d = s.doc();
                        d.header = header.text().into();
                        d.footer = footer.text().into();
                        d.number = num.is_active()
                    });
                    true
                })
            }
            "Número de página" => self.change(false, |s| s.doc().number ^= true),
            "Tabla" => {
                let (w, b) = self.dialog("Insertar tabla");
                let r = spin(&b, "Filas", 3., 1., 80., 1.);
                let c = spin(&b, "Columnas", 3., 1., 12., 1.);
                let a = DrawingArea::builder().content_height(120).build();
                for v in [&r, &c] {
                    let weak = a.downgrade();
                    v.connect_value_changed(move |_| {
                        if let Some(a) = weak.upgrade() {
                            a.queue_draw()
                        }
                    });
                }
                let (rr, cc) = (r.clone(), c.clone());
                a.set_draw_func(move |_, cr, w, h| {
                    let nx = cc.value_as_int();
                    let ny = rr.value_as_int().min(10);
                    let cw = w as f64 / nx as f64;
                    let ch = h as f64 / ny as f64;
                    for y in 0..ny {
                        for x in 0..nx {
                            cr.set_source_rgba(0.24, 0.52, 0.99, if y == 0 { 0.8 } else { 0.21 });
                            cr.rectangle(x as f64 * cw + 1., y as f64 * ch + 1., cw - 2., ch - 2.);
                            let _ = cr.fill();
                        }
                    }
                });
                b.append(&a);
                self.apply(&w, &b, move |u| {
                    let text =
                        vec!["\t".repeat(c.value_as_int() as usize - 1); r.value_as_int() as usize]
                            .join("\n");
                    u.change(false, |s| s.block(&text, |p| p.table = true));
                    true
                })
            }
            "Añadir fila" | "Añadir columna" | "Convertir en texto" => {
                let e = self.e.borrow();
                let d = &e.now.doc;
                let idx = d.index(e.now.pos);
                if !d.paras[idx].table {
                    drop(e);
                    self.hint.set_text("Coloca el cursor dentro de una tabla.");
                    return;
                }
                let a = d.paras[..idx]
                    .iter()
                    .rposition(|p| !p.table)
                    .map_or(0, |v| v + 1);
                let z = idx + d.paras[idx..].iter().take_while(|p| p.table).count();
                let ends: Vec<_> = d
                    .text
                    .split('\n')
                    .scan(0, |k, t| {
                        *k += t.len() + 1;
                        Some((*k - 1, t.matches('\t').count()))
                    })
                    .collect();
                drop(e);
                self.change(false, |s| match key {
                    "Añadir fila" => {
                        let (at, n) = ends[idx];
                        s.go(at, false);
                        s.replace(&format!("\n{}", "\t".repeat(n)));
                        s.go(at + 1, false)
                    }
                    "Añadir columna" => {
                        for &(at, _) in ends[a..z].iter().rev() {
                            s.go(at, false);
                            s.replace("\t")
                        }
                    }
                    _ => {
                        for p in &mut s.doc().paras[a..z] {
                            p.table = false
                        }
                    }
                })
            }
            "Papel" | "Márgenes" | "Orientación" | "Personalizar" => self.paper(key),
            "Páginas" => self.side.set_visible(!self.side.is_visible()),
            "Acercar" => self.zoom.set_value(self.zoom.value() + 10.),
            "Alejar" => self.zoom.set_value(self.zoom.value() - 10.),
            "100 %" => self.zoom.set_value(100.),
            "Ajustar ancho" | "Página completa" => {
                let p = self.e.borrow().book.paper.clone();
                let width = (self.scroll.width() as f64 - 2. * GAP) / p.w;
                let height = (self.scroll.height() as f64 - 2. * GAP) / p.h;
                self.zoom.set_value(
                    75. * if key == "Ajustar ancho" {
                        width
                    } else {
                        height.min(width)
                    },
                )
            }
            "Claro" | "Oscuro" | "Sistema" => {
                theme(key);
                let _ = fs::create_dir_all(data());
                let _ = fs::write(data().join("theme"), key);
            }
            "Ayuda" => self.error(HELP),
            "Recuento" => {
                let e = self.e.borrow();
                let d = &e.now.doc;
                self.error(&format!(
                    "{} páginas\n{} párrafos\n{} palabras\n{} caracteres",
                    e.book.len(),
                    d.paras.len(),
                    d.words(),
                    d.text.chars().count()
                ))
            }
            _ => {}
        }
    }
}
fn spin(b: &Row, name: &str, value: f64, min: f64, max: f64, step: f64) -> gtk::SpinButton {
    let r = Row::new(Horizontal, 12);
    let l = label(name, "heading");
    l.set_hexpand(true);
    r.append(&l);
    let s = gtk::SpinButton::with_range(min, max, step);
    s.set_value(value);
    r.append(&s);
    b.append(&r);
    s
}
fn arrows(scroll: &ScrolledWindow) -> Row {
    let row = Row::new(Horizontal, 0);
    let adj = scroll.hadjustment();
    let buttons = [("go-previous-symbolic", -1.), ("go-next-symbolic", 1.)].map(|(icon, dir)| {
        let b = Button::from_icon_name(icon);
        b.set_visible(false);
        b.add_css_class("flat");
        b.set_focus_on_click(false);
        let a = adj.clone();
        b.connect_clicked(move |_| a.set_value(a.value() + dir * a.page_size() * 0.65));
        b
    });
    row.append(&buttons[0]);
    row.append(scroll);
    row.append(&buttons[1]);
    let weak = row.downgrade();
    let refresh = move |a: &gtk::Adjustment| {
        if let Some(r) = weak.upgrade() {
            let show = r.width() > 0 && a.upper() > r.width() as f64 + 1.;
            buttons[0].set_visible(show);
            buttons[1].set_visible(show);
            buttons[0].set_sensitive(a.value() > 0.5);
            buttons[1].set_sensitive(a.value() + a.page_size() < a.upper() - 0.5);
        }
    };
    let update = refresh.clone();
    adj.connect_changed(refresh);
    adj.connect_value_changed(update);
    row
}

const HELP: &str = "Ctrl+N   Nuevo documento\nCtrl+O   Abrir DOCX\nCtrl+S   Guardar\nCtrl+Mayús+S   Guardar como\nCtrl+P   Imprimir\nCtrl+Intro   Salto de página\nMayús+Intro   Salto de línea\nCtrl+B / I / U   Negrita, cursiva, subrayado\nCtrl+L / E / R / J   Alineación\nCtrl+1 / 5 / 2   Interlineado\nCtrl+F   Buscar y reemplazar\nCtrl+Z / Y   Deshacer y rehacer\nCtrl+rueda   Zoom\nTab   Siguiente celda de tabla";
