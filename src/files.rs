use super::*;
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
fn atomic(path: &Path, b: &[u8]) -> Result<()> {
    let parent = path.parent().ok_or("Ruta inválida")?;
    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let tmp = parent.join(format!(".meridian-{}", glib::uuid_string_random()));
    let write = || -> std::io::Result<()> {
        let mut f = fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .mode(0o600)
            .open(&tmp)?;
        f.write_all(b)?;
        f.sync_all()?;
        fs::rename(&tmp, path)
    };
    write().map_err(|e| {
        let _ = fs::remove_file(tmp);
        e.to_string()
    })
}
pub fn load(app: &adw::Application, p: PathBuf) {
    if OPEN.with_borrow(|v| {
        v.iter().any(|u| {
            if u.original.as_ref() == Some(&p) || u.path.borrow().as_ref() == Some(&p) {
                u.win.present();
                true
            } else {
                false
            }
        })
    }) {
        return;
    }
    match word::open(&p) {
        Ok(d) => {
            build(app, d, Some(p));
        }
        Err(err) => {
            let u = build(app, Doc::default(), None);
            u.error(&format!("No se pudo leer el DOCX. {err}"))
        }
    }
}
impl Ui {
    pub fn app(&self) -> adw::Application {
        self.win.application().unwrap().downcast().unwrap()
    }
    pub fn open(self: &Rc<Self>, image: bool, recovery: bool) {
        let u = self.clone();
        glib::spawn_future_local(async move {
            let dialog = gtk::FileDialog::builder()
                .title(if image {
                    "Insertar imagen"
                } else if recovery {
                    "Recuperar borrador"
                } else {
                    "Abrir documento de Word"
                })
                .build();
            let filter = gtk::FileFilter::new();
            if image {
                filter.add_mime_type("image/png");
                filter.add_mime_type("image/jpeg");
                filter.set_name(Some("PNG y JPEG"))
            } else {
                filter.add_suffix("docx");
                filter.set_name(Some("Word · DOCX"))
            }
            let filters = gio::ListStore::new::<gtk::FileFilter>();
            filters.append(&filter);
            dialog.set_filters(Some(&filters));
            if recovery {
                let dir = data().join("recovery");
                let _ = fs::create_dir_all(&dir);
                dialog.set_initial_folder(Some(&gio::File::for_path(dir)))
            }
            if let Ok(f) = dialog.open_future(Some(&u.win)).await
                && let Some(p) = f.path()
            {
                if image {
                    let w = {
                        let e = u.e.borrow();
                        let p = &e.book.paper;
                        p.w - p.margins[0] - p.margins[2]
                    };
                    let im = fs::read(p)
                        .map_err(|e| e.to_string())
                        .and_then(|b| word::image(&b, w));
                    match im {
                        Ok(im) => u.change(false, |s| {
                            s.block("\u{fffc}", |p| {
                                p.image = Some(im.clone());
                                p.align = 1
                            })
                        }),
                        Err(e) => u.error(&e),
                    }
                } else {
                    load(&u.app(), p)
                }
            }
        });
    }
    pub fn save(self: &Rc<Self>, ask: bool, pdf: bool, exit: bool) {
        let u = self.clone();
        glib::spawn_future_local(async move {
            let current = u.path.borrow().clone();
            let path = if let Some(path) = current.as_ref().filter(|_| !ask && !pdf) {
                path.clone()
            } else {
                let name = current
                    .as_ref()
                    .or(u.original.as_ref())
                    .and_then(|p| p.file_stem())
                    .and_then(|n| n.to_str())
                    .unwrap_or("Documento");
                let ext = if pdf { "pdf" } else { "docx" };
                let suffix = if !pdf && u.original.is_some() && current.is_none() {
                    " - copia"
                } else {
                    ""
                };
                let chooser = gtk::FileDialog::builder()
                    .title(if pdf {
                        "Exportar PDF"
                    } else {
                        "Guardar documento de Word"
                    })
                    .initial_name(format!("{name}{suffix}.{ext}"))
                    .build();
                let Ok(file) = chooser.save_future(Some(&u.win)).await else {
                    return;
                };
                let Some(mut p) = file.path() else { return };
                if !p.extension().is_some_and(|s| s.eq_ignore_ascii_case(ext)) {
                    p.as_mut_os_string().push(format!(".{ext}"));
                    if p.exists() {
                        u.error("Ese nombre ya existe. Elige otro archivo.");
                        return;
                    }
                }
                p
            };
            if u.original.as_ref().is_some_and(|p| {
                p == &path
                    || p.canonicalize()
                        .is_ok_and(|s| Some(s) == path.canonicalize().ok())
            }) {
                u.error("Elige un nombre distinto para proteger el original de Word. Algunos elementos avanzados pueden perderse al convertirlo.");
                return;
            }
            let result = {
                let e = u.e.borrow();
                if pdf {
                    e.book.pdf(&e.now.doc)
                } else {
                    word::encode(&e.now.doc)
                }
            }
            .and_then(|b| atomic(&path, &b));
            if let Err(e) = result {
                u.error(&e);
                return;
            }
            if pdf {
                u.hint.set_text("PDF exportado")
            } else {
                let mut e = u.e.borrow_mut();
                e.saved = e.now.doc.clone();
                drop(e);
                u.path.replace(Some(path));
                let _ = fs::remove_file(&u.backup);
                u.sync(false);
                u.hint.set_text("Guardado");
                if exit {
                    u.win.close()
                }
            }
        });
    }
    pub fn print(&self) {
        let e = self.e.borrow();
        let paper = &e.book.paper;
        let setup = gtk::PageSetup::new();
        let size = gtk::PaperSize::new_custom(
            "meridian",
            paper.name(),
            paper.w,
            paper.h,
            gtk::Unit::Points,
        );
        setup.set_paper_size(&size);
        let op = gtk::PrintOperation::new();
        op.set_use_full_page(true);
        op.set_default_page_setup(Some(&setup));
        op.set_current_page(e.page() as i32);
        op.set_n_pages(e.book.len() as i32);
        let doc = e.now.doc.clone();
        drop(e);
        let book = layout::Book::new(&doc);
        op.connect_draw_page(move |_, ctx, n| {
            let c = ctx.cairo_context();
            let k = (ctx.width() / book.paper.w).min(ctx.height() / book.paper.h);
            c.scale(k, k);
            book.paint(&c, &doc, n as usize, 0..0, None)
        });
        if let Err(e) = op.run(gtk::PrintOperationAction::PrintDialog, Some(&self.win)) {
            self.error(&e.to_string())
        }
    }
    pub fn protect(self: &Rc<Self>) {
        let weak = Rc::downgrade(self);
        let mut last = 0;
        glib::timeout_add_local(Duration::from_secs(8), move || {
            let Some(u) = weak.upgrade() else {
                return glib::ControlFlow::Break;
            };
            if u.rev.get() != last {
                let e = u.e.borrow();
                if e.dirty() {
                    match word::encode(&e.now.doc).and_then(|b| atomic(&u.backup, &b)) {
                        Ok(_) => last = u.rev.get(),
                        Err(_) => u
                            .hint
                            .set_text("No se pudo guardar la copia de recuperación"),
                    }
                } else {
                    let _ = fs::remove_file(&u.backup);
                    last = u.rev.get()
                }
            }
            glib::ControlFlow::Continue
        });
        let weak = Rc::downgrade(self);
        self.win.connect_close_request(move |win| {
            if let Some(u) = weak.upgrade() {
                if u.e.borrow().dirty() {
                    let dialog = gtk::AlertDialog::builder()
                        .message("¿Guardar los cambios antes de cerrar?")
                        .buttons(["Cancelar", "Descartar", "Guardar"])
                        .default_button(2)
                        .cancel_button(0)
                        .build();
                    glib::spawn_future_local(async move {
                        match dialog.choose_future(Some(&u.win)).await {
                            Ok(1) => {
                                let mut e = u.e.borrow_mut();
                                e.saved = e.now.doc.clone();
                                drop(e);
                                u.win.close()
                            }
                            Ok(2) => u.save(false, false, true),
                            _ => {}
                        }
                    });
                    return glib::Propagation::Stop;
                }
                let _ = fs::remove_file(&u.backup);
                u.im.set_client_widget(None::<&gtk::Widget>);
            }
            OPEN.with_borrow_mut(|v| v.retain(|u| u.win != *win));
            glib::Propagation::Proceed
        });
    }
}
