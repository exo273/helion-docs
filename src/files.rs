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
}
