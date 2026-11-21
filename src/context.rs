use super::*;
type Item = (&'static str, &'static str);

fn popup(
    parent: &impl IsA<gtk::Widget>,
    point: (f64, f64),
    items: Vec<Item>,
    run: impl Fn(&'static str) + 'static,
) {
    let pop = gtk::Popover::new();
    pop.set_has_arrow(false);
    pop.set_parent(parent);
    pop.set_pointing_to(Some(&gdk::Rectangle::new(
        point.0 as i32,
        point.1 as i32,
        1,
        1,
    )));
    let col = Row::new(Vertical, 2);
    let run = Rc::new(run);
    for (key, icon) in items {
        if key.is_empty() {
            col.append(&gtk::Separator::new(Horizontal));
            continue;
        }
        let row = Row::new(Horizontal, 12);
        let image = gtk::Image::from_icon_name(icon);
        if !gtk::IconTheme::for_display(&image.display()).has_icon(icon) {
            image.set_icon_name(Some("go-next-symbolic"))
        }
        row.append(&image);
        let name = Label::new(Some(tr(key)));
        name.set_xalign(0.);
        name.set_hexpand(true);
        row.append(&name);
        if let Some(h) = shortcuts::hint(key) {
            let accel = Label::new(Some(&h));
            accel.add_css_class("dim-label");
            accel.add_css_class("caption");
            row.append(&accel)
        }
        let b = Button::builder().child(&row).focus_on_click(false).build();
        b.set_widget_name(key);
        b.add_css_class("flat");
        b.add_css_class("context-action");
        b.update_property(&[gtk::accessible::Property::Label(tr(key))]);
        let weak = pop.downgrade();
        let run = run.clone();
        b.connect_clicked(move |_| {
            if let Some(p) = weak.upgrade() {
                p.popdown()
            }
            run(key)
        });
        col.append(&b)
    }
    let sc = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .propagate_natural_height(true)
        .max_content_height(490)
        .min_content_width(245)
        .child(&col)
        .build();
    pop.set_child(Some(&sc));
    pop.connect_closed(|p| {
        if p.parent().is_some() {
            p.unparent()
        }
    });
    pop.popup();
}
const SEP: Item = ("", "");

impl Ui {
    pub fn context(self: &Rc<Self>, point: Option<(f64, f64)>) {
        self.area.grab_focus();
        self.extend.set(false);
        if let Some((x, y)) = point {
            if let Some((obj, _)) = self.object_hit(x, y) {
                self.go(obj.at, false);
                self.go(obj.at + 3, true)
            } else {
                let i = self.hit(x, y);
                let r = self.e.borrow().now.selection();
                if r.is_empty() || i < r.start || i > r.end {
                    self.go(i, false)
                }
            }
        }
        let e = self.e.borrow();
        let s = &e.now;
        let r = s.selection();
        let point = point.unwrap_or_else(|| {
            let l = &e.book.lines[e.book.index(s.pos)];
            let k = self.scale();
            let n = e.page();
            (
                self.left(e.book.paper(n).w) + k * l.cx(s.pos),
                e.book.origin(n, k) + k * (l.y + l.h),
            )
        });
        let mut items = vec![];
        if !r.is_empty() {
            items.extend([
                ("Cortar", "edit-cut-symbolic"),
                ("Copiar", "edit-copy-symbolic"),
            ])
        }
        items.extend([
            ("Pegar", "edit-paste-symbolic"),
            ("Pegar sin formato", "edit-paste-symbolic"),
            SEP,
        ]);
        if r.len() == 3 && s.doc.images.contains_key(&r.start) {
            items.extend([
                ("Editar objeto", "document-edit-symbolic"),
                ("Reemplazar", "image-x-generic-symbolic"),
                ("Pie de imagen", "insert-text-symbolic"),
                ("Eliminar", "user-trash-symbolic"),
            ]);
        } else if s.doc.paras[s.doc.index(r.start)].table.is_some() {
            items.extend([
                ("Estilos de tabla", "applications-graphics-symbolic"),
                ("Filas", "view-list-symbolic"),
                ("Columnas de tabla", "view-dual-symbolic"),
                ("Opciones de fila", "preferences-system-symbolic"),
                ("Combinar", "list-add-symbolic"),
                ("Dividir", "view-grid-symbolic"),
                ("Distribuir", "view-more-symbolic"),
                SEP,
                ("Fuente", "font-x-generic-symbolic"),
                ("Párrafo", "format-justify-left-symbolic"),
            ]);
        } else {
            if !r.is_empty() {
                items.extend([
                    ("Negrita", "format-text-bold-symbolic"),
                    ("Cursiva", "format-text-italic-symbolic"),
                    ("Subrayado", "format-text-underline-symbolic"),
                ])
            }
            items.extend([
                ("Fuente", "font-x-generic-symbolic"),
                ("Párrafo", "format-justify-left-symbolic"),
                ("Estilos", "applications-graphics-symbolic"),
                ("Enlace", "insert-link-symbolic"),
                ("Ortografía", "tools-check-spelling-symbolic"),
            ])
        }
        items.extend([
            SEP,
            ("Comentar", "mail-message-new-symbolic"),
            ("Seleccionar todo", "edit-select-all-symbolic"),
        ]);
        drop(e);
        let weak = Rc::downgrade(self);
        popup(&self.area, point, items, move |key| {
            if let Some(u) = weak.upgrade() {
                u.area.grab_focus();
                if key == "Eliminar" {
                    u.change(false, |s| s.replace(""))
                } else {
                    u.command(key)
                }
            }
        })
    }
}
