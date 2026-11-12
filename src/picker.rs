use super::*;
use gtk::cairo::Context;

pub fn grid() -> gtk::Grid {
    gtk::Grid::builder()
        .row_spacing(8)
        .column_spacing(8)
        .column_homogeneous(true)
        .build()
}
pub fn mark(b: &Button, active: bool) {
    if active {
        b.add_css_class("picked")
    } else {
        b.remove_css_class("picked")
    }
}
pub fn card(b: &Button, name: &str, active: bool, draw: impl Fn(&Context, f64, f64) + 'static) {
    card_caption(b, name, active, true, draw)
}
pub fn card_caption(
    b: &Button,
    name: &str,
    active: bool,
    wrap: bool,
    draw: impl Fn(&Context, f64, f64) + 'static,
) {
    let v = Row::new(Vertical, 5);
    let a = DrawingArea::builder()
        .content_width(78)
        .content_height(54)
        .build();
    a.set_draw_func(move |_, c, w, h| draw(c, w as f64, h as f64));
    v.append(&a);
    let t = Label::new(Some(tr(name)));
    t.set_wrap(wrap);
    t.set_max_width_chars(16);
    t.set_justify(gtk::Justification::Center);
    t.add_css_class("heading");
    v.append(&t);
    b.set_child(Some(&v));
    b.set_tooltip_text(Some(tr(name)));
    b.remove_css_class("flat");
    b.add_css_class("visual-card");
    mark(b, active);
}

// The selection model stays independent of the preview widgets.
pub fn menu(
    model: &gtk::DropDown,
    names: &[&str],
    cols: i32,
    paint: impl Fn(&Button, usize),
) -> gtk::MenuButton {
    let header = gtk::MenuButton::new();
    let pop = gtk::Popover::new();
    let grid = grid();
    pop.set_child(Some(&grid));
    header.set_popover(Some(&pop));
    model
        .bind_property("sensitive", &header, "sensitive")
        .sync_create()
        .build();
    for (i, name) in names.iter().enumerate() {
        let b = Button::new();
        paint(&b, i);
        b.add_css_class("visual-card");
        let i = i as i32;
        let caption = tr(name).to_owned();
        let top = header.downgrade();
        let weak = b.downgrade();
        let refresh = move |m: &gtk::DropDown| {
            let active = m.selected() == i as u32;
            if let Some(b) = weak.upgrade() {
                mark(&b, active)
            }
            if active && let Some(top) = top.upgrade() {
                top.set_label(&caption)
            }
        };
        refresh(model);
        model.connect_selected_notify(refresh);
        let pop = pop.downgrade();
        let model = model.clone();
        b.connect_clicked(move |_| {
            if let Some(p) = pop.upgrade() {
                p.popdown()
            }
            model.set_selected(i as u32);
        });
        grid.attach(&b, i % cols, i / cols, 1, 1)
    }
    header
}
