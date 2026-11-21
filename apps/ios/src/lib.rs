#[cfg(target_os = "ios")]
#[unsafe(no_mangle)]
pub extern "C" fn ubuzima_ios_main() {
    let root = std::path::PathBuf::from(std::env::var_os("HOME").expect("iOS sandbox HOME"))
        .join("Library/Application Support/UbuzimaAI");
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Wgpu,
        run_and_return: false,
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("UbuzimaAI")
            .with_fullscreen(true),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "UbuzimaAI",
        options,
        Box::new(move |cc| {
            Ok(Box::new(
                ubuzima_app::App::new(cc, root)
                    .map_err(|e| std::io::Error::other(e.to_string()))?,
            ))
        }),
    );
}
