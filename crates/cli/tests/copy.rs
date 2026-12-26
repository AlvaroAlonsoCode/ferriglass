//! Copied components must build in an app that only has the core crate.

use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

fn ferriglass(args: &[&str], dir: &Path) -> bool {
    Command::new(env!("CARGO_BIN_EXE_ferriglass"))
        .args(args)
        .arg("--dir")
        .arg(dir)
        .status()
        .unwrap()
        .success()
}

fn fresh_dir(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if dir.exists() {
        fs::remove_dir_all(&dir).unwrap();
    }
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn each_component_compiles_on_its_own() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let root = root.canonicalize().unwrap();
    let app = fresh_dir("blank-app");
    let core = root.join("crates/ferriglass");
    fs::write(
        app.join("Cargo.toml"),
        format!(
            "[package]\nname = \"blank-app\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n\
             [workspace]\n\n[dependencies]\negui = \"*\"\n\
             ferriglass = {{ path = {core:?}, default-features = false }}\n"
        ),
    )
    .unwrap();
    fs::copy(root.join("Cargo.lock"), app.join("Cargo.lock")).unwrap();

    // One program per component, so that a missing dependency can't go unnoticed.
    let mut count = 0;
    for entry in fs::read_dir(core.join("src/components")).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_stem().unwrap().to_str().unwrap();
        if name == "mod" {
            continue;
        }
        let bin = app.join("src/bin").join(name);
        assert!(ferriglass(&["add", name], &bin.join("components")));
        fs::write(bin.join("main.rs"), "mod components;\n\nfn main() {}\n").unwrap();
        count += 1;
    }
    assert!(count > 0);

    let status = Command::new(env!("CARGO"))
        .args(["check", "--bins", "--quiet"])
        .env("CARGO_TARGET_DIR", app.join("target"))
        .current_dir(&app)
        .status()
        .unwrap();
    assert!(status.success());
}

#[test]
fn keeps_your_changes_unless_told_otherwise() {
    let dir = fresh_dir("keep");
    let button = dir.join("button.rs");
    assert!(ferriglass(&["add", "button"], &dir));
    fs::write(&button, "// mine").unwrap();

    assert!(ferriglass(&["add", "button", "card"], &dir));
    assert_eq!(fs::read_to_string(&button).unwrap(), "// mine");
    let modules = fs::read_to_string(dir.join("mod.rs")).unwrap();
    assert_eq!(modules.matches("pub mod button;").count(), 1);
    assert!(modules.contains("pub mod card;"));

    assert!(ferriglass(&["add", "button", "--overwrite"], &dir));
    assert_ne!(fs::read_to_string(&button).unwrap(), "// mine");
}

#[test]
fn unknown_components_fail() {
    assert!(!ferriglass(&["add", "crab"], &fresh_dir("unknown")));
}
