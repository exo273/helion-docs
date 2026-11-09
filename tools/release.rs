// Run from the repository root. Only stages artifacts, never publishes or installs.
use std::{env, fs, path::PathBuf, process::Command};
fn run(cmd: &mut Command) {
    eprintln!("+ {cmd:?}");
    assert!(cmd.status().unwrap().success(), "{cmd:?}");
}
fn tool(program: &str, args: &[&str]) {
    run(Command::new(program).args(args));
}
