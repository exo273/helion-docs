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
}
