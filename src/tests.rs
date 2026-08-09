use super::*;
use layout::Book;
fn roundtrip(d: &Doc) -> Doc {
    let tmp = std::env::temp_dir().join(format!("{}.docx", glib::uuid_string_random()));
    fs::write(&tmp, word::encode(d).unwrap()).unwrap();
    let read = word::open(&tmp).unwrap();
    fs::remove_file(tmp).unwrap();
    read
}
#[test]
fn page_break_roundtrip() {
    let d = sample::example();
    let v = roundtrip(&d);
    assert_eq!(v.text, d.text);
    assert_eq!(v.header, d.header);
    assert_eq!(v.footer, d.footer);
    assert!(v.number);
    assert_eq!(Book::new(&v).len(), 2);
    assert_eq!(v.paras.iter().filter(|p| p.table).count(), 5);
    assert_eq!(v.paras.iter().filter(|p| p.list == 2).count(), 3);
    assert!(v.font(1).bold);
    assert_eq!(v.font(1).size, 25.);
    assert_eq!(v.paras.iter().filter(|p| p.page).count(), 1)
}
#[test]
fn native_layout_and_word_units() {
    for (name, w, h) in PAPERS {
        for land in [true, false] {
            let mut d = sample::example();
            d.paper.w = pt(if land { *h } else { *w });
            d.paper.h = pt(if land { *w } else { *h });
            d.paper.margins = [25., 30., 40., 55.];
            let v = roundtrip(&d);
            assert_eq!(v.paper.name(), *name);
            assert_eq!(v.paper.margins, d.paper.margins);
            assert!((d.paper.w - v.paper.w).abs() < 0.03);
            assert!((d.paper.h - v.paper.h).abs() < 0.03);
            let b = Book::new(&v);
            assert!(b.len() >= 2);
            assert!(b.pdf(&v).unwrap().starts_with(b"%PDF"));
            if !land && let Ok(dir) = std::env::var("DOCS_FIXTURES") {
                let path = Path::new(&dir).join(name.split(' ').next().unwrap());
                fs::write(path.with_extension("docx"), word::encode(&v).unwrap()).unwrap();
                fs::write(path.with_extension("pdf"), b.pdf(&v).unwrap()).unwrap()
            }
        }
    }
}
#[test]
fn auto_pages_and_reflow() {
    let mut d = Doc::default();
    d.replace(
        0..0,
        &"Cada página necesita espacio para escribir y editar. ".repeat(500),
        &Font::default(),
    );
    let b = Book::new(&d);
    assert!(b.len() > 3);
    for line in &b.lines {
        assert!(line.y >= 72. && line.y + line.h <= d.paper.h - 72.01 + 0.02)
    }
    for i in 0..b.len() {
        assert_eq!(b.lines[b.index(b.start(i))].page, i)
    }
    d.paper.margins = [30.; 4];
    assert!(Book::new(&d).len() < b.len());
}
#[test]
fn paragraph_measurement() {
    let mut d = Doc::default();
    d.replace(0..0, "Primero\nSegundo\nTercero", &Font::default());
    d.paras[1].page = true;
    let b = Book::new(&d);
    assert_eq!(b.len(), 2);
    assert_eq!(b.hit(1, 72., 72.), 8);
    assert_eq!(b.hit(0, 74., 75.), 0);
    assert_eq!(b.start(1), 8);
}
#[test]
fn edit_history() {
    let mut e = Editor::new(Doc::default());
    e.change(true, |s| s.replace("Hola"));
    e.change(false, |s| s.enter(true));
    assert!(e.dirty());
    assert_eq!(e.book.len(), 2);
    e.history(false);
    assert_eq!(e.book.len(), 1);
    e.history(false);
    assert!(!e.dirty());
    e.history(true);
    assert_eq!(e.now.doc.text, "Hola");
}
#[test]
fn text_styles_and_special_characters() {
    let mut s = State::default();
    s.replace("María & Tomás <libro> 🦀");
    s.anchor = 0;
    s.format(|f| {
        f.mark = Some(0xffddcc);
        f.ink = 0x235588;
        f.italic = true;
        f.underline = true
    });
    let v = roundtrip(&s.doc);
    assert_eq!(s.doc.text, v.text);
    assert_eq!(s.doc.font(2), v.font(2))
}
#[test]
fn picture() {
    let surf = gtk::cairo::ImageSurface::create(gtk::cairo::Format::ARgb32, 80, 60).unwrap();
    let mut png = vec![];
    surf.write_to_png(&mut png).unwrap();
    let im = word::image(&png, 200.).unwrap();
    let mut s = State::default();
    s.insert_image(im);
    let v = roundtrip(&s.doc);
    assert_eq!(v.images.values().next().unwrap().w, 60.);
    assert_eq!(Book::new(&v).len(), 1)
}
#[test]
fn external_docx() {
    {
        let file = std::env::var("EXTERNAL_DOCX").unwrap_or_else(|_| "Bienvenida.docx".to_string());
        let d = word::open(Path::new(&file)).unwrap();
        assert!(d.text.contains("primera página"));
        assert!(d.text.contains("Antes de compartir"));
        assert_eq!(Book::new(&d).len(), 2);
        assert_eq!(d.text, roundtrip(&d).text)
    }
}
#[test]
fn oversized_row_continues() {
    let mut s = State::default();
    s.block(
        &format!("{}\t{}", "Palabra ".repeat(500), "Celda ".repeat(650)),
        |p| p.table = true,
    );
    let b = Book::new(&s.doc);
    assert!(b.len() > 1);
    assert!(b.lines.windows(2).all(|v| v[0].start <= v[1].start));
    assert!(b.lines.iter().all(|l| l.y + l.h <= b.paper.h - 72. + 0.01));
}
#[test]
fn rich_clipboard() {
    let mut a = State::default();
    a.replace("Texto ");
    a.format(|f| f.italic = true);
    a.replace("con énfasis");
    a.anchor = 0;
    let mut s = State::default();
    s.replace("Inicio ");
    s.paste(&a);
    assert_eq!(s.doc.text, "Inicio Texto con énfasis");
    assert!(!s.doc.font(9).italic);
    assert!(s.doc.font(s.pos).italic)
}

#[test]
fn inline_images_edit_and_paste() {
    let mut s = State::default();
    s.replace("Á\u{fffc}\u{fffc} fin");
    for (at, w) in [(2, 80), (5, 120)] {
        let surf = cairo::ImageSurface::create(cairo::Format::ARgb32, w, 60).unwrap();
        let mut png = vec![];
        surf.write_to_png(&mut png).unwrap();
        s.doc().images.insert(at, word::image(&png, 200.).unwrap());
    }
    s.go(5, false);
    s.enter(false);
    assert_eq!(s.doc.images[&6].w, 90.);
    s.go(5, true);
    s.replace("");
    s.go(2, false);
    s.go(8, true);
    let mut dst = State::default();
    dst.replace("Hola ");
    dst.paste(&s);
    let d = roundtrip(&dst.doc);
    assert_eq!(d.images.len(), 2);
    assert_eq!(d.images[&5].w, 60.);
    assert_eq!(d.images[&8].w, 90.);
    assert_eq!(d.text, dst.doc.text);
    let b = Book::new(&d);
    assert!(b.lines[0].cx(11) - b.lines[0].cx(5) > 145.);
    assert!(b.pdf(&d).is_ok());
}
#[test]
fn document_language_and_links() {
    let mut d = Doc {
        language: "es-CL".into(),
        ..Default::default()
    };
    d.append("Ir a ", &Font::default());
    d.append(
        "edición",
        &Font {
            bold: true,
            link: Some("https://example.org/?a=1&b=2".into()),
            ..Default::default()
        },
    );
    let other = roundtrip(&d);
    assert_eq!(other.language, d.language);
    assert_eq!(other.font(7), d.font(7));
    assert!(other.warnings.is_empty());
}
#[test]
fn preferred_column() {
    let mut d = Doc::default();
    d.replace(0..0, "abcdefgh\nx\nabcdefgh", &Font::default());
    let b = Book::new(&d);
    let x = b.lines[0].cx(6);
    assert_eq!(b.vertical(&d, 1, x), 10);
    assert_eq!(b.vertical(&d, 2, x), 17);
}
