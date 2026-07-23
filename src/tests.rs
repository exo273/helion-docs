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
