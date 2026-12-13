fn main() {
    let manifest = tauri_build::AppManifest::new().commands(&[
        "game_view",
        "game_new",
        "game_submit",
        "game_save",
        "game_load",
        "game_close",
    ]);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(manifest))
        .expect("desktop manifest");
}
