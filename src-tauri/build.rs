fn main() {
    // frontendDist ("../www") is a plain static folder, not a build output, so
    // Cargo has no Rust-source signal that it changed. Without this, an
    // incremental release build can relink with the previous build's
    // already-embedded (and now stale) frontend assets.
    println!("cargo:rerun-if-changed=../www");
    tauri_build::build()
}
