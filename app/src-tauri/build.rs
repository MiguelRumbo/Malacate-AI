fn main() {
    // Tauri exige que exista, aunque la pantalla aún no se haya compilado.
    std::fs::create_dir_all("../dist").unwrap();
    tauri_build::build()
}
