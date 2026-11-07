// Run inside an isolated graphical session with the previous and new binaries.
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};
fn launch(home: &Path, label: &str) {
    let mut child = Command::new(home.join(".local/bin/meridian-docs"))
        .env("HOME", home)
        .env("XDG_DATA_HOME", home.join("data"))
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env("XDG_CACHE_HOME", home.join("cache"))
        .env("G_DEBUG", "fatal-criticals")
        .arg(Path::new("Bienvenida.docx").canonicalize().unwrap())
        .spawn()
        .unwrap();
    std::thread::sleep(Duration::from_millis(1800));
    assert!(child.try_wait().unwrap().is_none(), "{label}");
    child.kill().unwrap();
    child.wait().unwrap();
}
