//! Build script: make sure the UI Tauri embeds is the current one.
//!
//! Tauri embeds `../ui`, which `tauri build` fills from `sync-ui.js`. A plain `cargo build`
//! skips that step, so a stale copy could be baked into the binary while every check passed.
//! The page and this guard share one build stamp, so a mismatch fails the build instead of
//! shipping an old panel.

use std::fs;
use std::path::Path;
use std::process::Command;

const STAMP_PREFIX: &str = "<meta name=\"ui-build\" content=\"";

fn stamp_of(path: &Path) -> Option<String> {
    let text = fs::read_to_string(path).ok()?;
    let at = text.find(STAMP_PREFIX)? + STAMP_PREFIX.len();
    let rest = &text[at..];
    Some(rest[..rest.find('"')?].to_string())
}

fn sync_ui() {
    match Command::new("node").arg("sync-ui.js").current_dir("..").status() {
        Ok(_) => {}
        Err(e) => println!("cargo:warning=could not run `node sync-ui.js`: {e}"),
    }
}

fn main() {
    let want = std::env::var("CARGO_PKG_VERSION").unwrap_or_default();
    let built = Path::new("../ui/index.html");

    if stamp_of(built).as_deref() != Some(want.as_str()) {
        sync_ui();
    }

    match stamp_of(built) {
        Some(have) if have == want => {}
        Some(have) => panic!(
            "../ui/index.html carries UI {have} but this crate is {want}: run `node sync-ui.js` in rust/"
        ),
        None => panic!("../ui/index.html is missing or has no ui-build stamp: run `node sync-ui.js` in rust/"),
    }

    println!("cargo:rerun-if-changed=../ui/index.html");
    println!("cargo:rerun-if-changed=../ui/i18n.json");
    tauri_build::build()
}
