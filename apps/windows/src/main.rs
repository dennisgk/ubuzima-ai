use eframe::egui;
fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().collect();
    if args.contains(&"--vision-regression".into()) {
        ubuzima_app::speech_checks::vision_regression().expect("Native vision regression");
        return Ok(());
    }
    if args.contains(&"--context-regression".into()) {
        ubuzima_app::speech_checks::context_regression().expect("Native context regression");
        return Ok(());
    }
    if args.contains(&"--advice-check".into()) {
        ubuzima_app::speech_checks::advice().expect("Advice and contextual-action checks");
        return Ok(());
    }
    if args.contains(&"--gpu-adapters-check".into()) {
        ubuzima_app::native::gpu_adapters_check().expect("GPU adapter inference checks");
        return Ok(());
    }
    if args.contains(&"--gpu-speech-check".into()) {
        ubuzima_app::speech_checks::gpu_transcription().expect("GPU transcription checks");
        return Ok(());
    }
    if args.contains(&"--speech-smoke".into()) {
        ubuzima_app::speech_checks::run().expect("Native speech checks");
        return Ok(());
    }
    if args.contains(&"--resident-smoke".into()) {
        ubuzima_app::speech_checks::resident().expect("Resident Qwen checks");
        return Ok(());
    }
    if args.contains(&"--workflow-smoke".into()) {
        ubuzima_app::speech_checks::workflow().expect("Native tool/context/automatic-image checks");
        return Ok(());
    }
    if args.contains(&"--stream-smoke".into()) {
        ubuzima_app::speech_checks::streaming().expect("Native streaming check");
        return Ok(());
    }
    let arg = |key: &str| {
        args.iter()
            .position(|a| a == key)
            .and_then(|i| args.get(i + 1))
            .cloned()
    };
    if args.contains(&"--smoke".into()) {
        ubuzima_app::native::smoke().expect("Native inference smoke test");
        return Ok(());
    }
    if args.contains(&"--diddoe-smoke".into()) {
        ubuzima_app::native::diddoe_smoke().expect("Diddoe native checkpoint tests");
        return Ok(());
    }
    if args.contains(&"--qwen-smoke".into()) {
        ubuzima_app::native::qwen_smoke().expect("Qwen native smoke test");
        return Ok(());
    }
    if args.contains(&"--translation-smoke".into()) {
        ubuzima_app::native::translation_smoke().expect("Native translation smoke test");
        return Ok(());
    }
    if args.contains(&"--pressure-smoke".into()) {
        ubuzima_app::native::pressure_smoke().expect("Native pressure pipeline test");
        return Ok(());
    }
    if args.contains(&"--tts-smoke".into()) {
        ubuzima_app::native::tts_smoke().expect("Native Kinyarwanda speech test");
        return Ok(());
    }
    if args.contains(&"--translation-regression".into()) {
        ubuzima_app::native::translation_regression().expect("Translation regression");
        return Ok(());
    }
    if args.contains(&"--qwen7-smoke".into()) {
        ubuzima_app::native::qwen7_smoke().expect("Qwen 7B native smoke");
        return Ok(());
    }
    let width = arg("--width")
        .and_then(|s| s.parse::<f32>().ok())
        .unwrap_or(393.);
    let root = arg("--data")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            std::env::var_os("LOCALAPPDATA")
                .map(std::path::PathBuf::from)
                .unwrap_or_else(std::env::temp_dir)
                .join("UbuzimaAI")
        });
    let scroll = arg("--scroll").and_then(|s| s.parse::<f32>().ok());
    let language = arg("--language");
    let screen = arg("--screen");
    let capture = arg("--capture");
    let safe = args.contains(&"--safe-area".into());
    let keyboard = args.contains(&"--keyboard".into());
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Wgpu,
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([width, 852.])
            .with_min_inner_size([320., 480.]),
        ..Default::default()
    };
    eframe::run_native(
        "UbuzimaAI",
        options,
        Box::new(move |cc| {
            let mut app = ubuzima_app::App::new(cc, root)
                .map_err(|e| std::io::Error::other(e.to_string()))?;
            if let Some(name) = screen {
                app.fixture(&name);
            }
            app.capture = capture.map(Into::into);
            app.initial_scroll = scroll;
            if let Some(l) = language {
                app.set_language_code(&l);
            }
            app.safe = safe;
            app.keyboard = keyboard;
            Ok(Box::new(app))
        }),
    )
}
