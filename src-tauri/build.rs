fn main() {
    // `tauri::generate_context!` reads the desktop icons at compile time but
    // does not register them with Cargo. Track them so icon-only changes force
    // a rebuild instead of reusing a stale `bun tauri dev` binary.
    for entry in std::fs::read_dir("icons").expect("read the icons directory") {
        let path = entry.expect("read an icon entry").path();
        if path.is_file() {
            println!("cargo:rerun-if-changed={}", path.display());
        }
    }

    tauri_build::build()
}
