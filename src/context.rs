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
