//! CLI-only checks: no microphone capture, GUI actions or audio playback.
use std::{
    path::Path,
    sync::{Arc, atomic::AtomicBool},
};
pub fn run() -> Result<(), String> {
    let root = Path::new("reports/private/speech-check");
    std::fs::create_dir_all(root).map_err(|e| e.to_string())?;
    let mut results = vec![];
    for (language, text) in [
        (
            "en",
            "My headache started yesterday. The pain is five out of ten.",
        ),
        (
            "fr",
            "J'ai mal à la tête depuis hier. La douleur est de cinq sur dix.",
        ),
        ("rw", "Ndumva mbabara mu mutwe."),
    ] {
        let path = root.join(format!("{language}.wav"));
        let tts = crate::native::synthesize_language(
            text,
            language,
            &path,
            Arc::new(AtomicBool::new(false)),
        )?;
        let (samples, rate) = crate::audio::read_wav(&path)?;
        let mono = crate::voice::resample(&samples, rate);
        let rms = (mono.iter().map(|x| x * x).sum::<f32>() / mono.len() as f32).sqrt();
        if rms < 0.001 {
            return Err(format!("Silent {language} voice waveform"));
        }
        let asr = crate::voice::transcribe(&mono, language, Arc::new(AtomicBool::new(false)))?;
        results.push(serde_json::json!({"language":language,"reference_text":text,"synthesis":tts,"transcription":asr,"waveform_rms":rms,"synthetic_speech":true}));
        std::fs::write(
            "reports/speech_native_checks.json",
            serde_json::to_vec_pretty(&results).unwrap(),
        )
        .map_err(|e| e.to_string())?;
        println!(
            "{language}: {}",
            asr["result"]["text"].as_str().unwrap_or("")
        );
    }
    Ok(())
}
pub fn resident() -> Result<(), String> {
    crate::native::warm_llm();
    let mut rows = vec![];
    for cycle in 0..2 {
        let started = std::time::Instant::now();
        let mut state = ubuzima_core::State::default();
        let mut form = ubuzima_core::Form::new();
        form.answers[7] = "7".into();
        state.forms.push(form);
        let context = crate::records_context::build(&state, "What severity is saved in my form?");
        let mut result = crate::native::chat(
            serde_json::json!({"messages":[{"role":"user","text":"What severity is saved in my form? Answer with the number only."}],"records_context":context,"max_tokens":16}),
            Arc::new(AtomicBool::new(false)),
        )?;
        if result["runtime"]["model_load_count"] != 1 {
            return Err("Qwen reloaded between requests".into());
        }
        if !result["result"]["text"]
            .as_str()
            .unwrap_or("")
            .contains('7')
        {
            return Err("Qwen did not use the saved form severity".into());
        }
        result["cycle"] = serde_json::json!(cycle);
        result["total_seconds"] = serde_json::json!(started.elapsed().as_secs_f64());
        rows.push(result);
        if cycle == 0 {
            let image = Path::new("reports/private/resident-image.png");
            image::RgbImage::from_fn(224, 224, |x, y| image::Rgb([x as u8, y as u8, 128]))
                .save(image)
                .map_err(|e| e.to_string())?;
            rows.push(crate::native::classify(
                "RevelaCap/clinical-skin-condition-v1",
                image,
            )?);
            let tts = Path::new("reports/private/resident-speech.wav");
            rows.push(crate::native::synthesize_language(
                "Test de lecture.",
                "fr",
                tts,
                Arc::new(AtomicBool::new(false)),
            )?);
        }
    }
    std::fs::write(
        "reports/resident_qwen_checks.json",
        serde_json::to_vec_pretty(&rows).unwrap(),
    )
    .map_err(|e| e.to_string())
}
pub fn vision_regression() -> Result<(), String> {
    #[cfg(feature = "llama")]
    {
        unsafe extern "C" {
            fn ubuzima_mtmd_test_exception() -> i32;
        }
        if unsafe { ubuzima_mtmd_test_exception() } != -1001 {
            return Err("Native exception boundary did not catch the injected C++ error".into());
        }
    }
    std::fs::create_dir_all("reports/private").map_err(|e| e.to_string())?;
    let mut results = vec![];
    for (w, h) in [(224, 224), (4032, 3024), (3024, 4032), (8192, 64)] {
        eprintln!("Vision regression: {w}x{h}");
        let path = Path::new("reports/private/vision-regression.png");
        image::RgbImage::from_pixel(w, h, image::Rgb([255, 0, 0]))
            .save(path)
            .map_err(|e| e.to_string())?;
        let result = crate::native::auto_classify(path, serde_json::json!({"records":[]}))?;
        if result["status"] != "ok" || !result["result"].is_object() {
            return Err("Vision pipeline returned no structured result".into());
        }
        if image::image_dimensions(path).map_err(|e| e.to_string())? != (w, h) {
            return Err("Vision preprocessing changed the saved original".into());
        }
        results.push(serde_json::json!({"source_dimensions":[w,h],"output":result}));
        std::fs::write(
            "reports/vision_regression.json",
            serde_json::to_vec_pretty(&results).unwrap(),
        )
        .map_err(|e| e.to_string())?;
    }
    let invalid = Path::new("reports/private/invalid-image.png");
    std::fs::write(invalid, b"invalid image data").map_err(|e| e.to_string())?;
    if crate::native::auto_classify(invalid, serde_json::json!({"records":[]})).is_ok() {
        return Err("Corrupt image should return an error".into());
    }
    let recovery = crate::native::chat(
        serde_json::json!({"messages":[{"role":"user","text":"Reply with the number 4."}],"max_tokens":16}),
        Arc::new(AtomicBool::new(false)),
    )?;
    if !recovery["result"]["text"]
        .as_str()
        .unwrap_or("")
        .contains('4')
    {
        return Err("Resident Qwen did not recover after rejected image".into());
    }
    Ok(())
}
pub fn context_regression() -> Result<(), String> {
    let mut messages = vec![];
    for i in 0..18 {
        let marker = if i == 0 {
            "The synthetic reference code is APRICOT-4729. "
        } else {
            ""
        };
        let filler = "The synthetic diary records a routine check and no new details. ".repeat(40);
        messages.push(serde_json::json!({"role":if i%2==0 {"user"} else {"assistant"},"text":format!("Entry {i}. {marker}{filler}")}));
    }
    messages.push(serde_json::json!({"role":"user","text":"What was the synthetic reference code in entry 0? Reply only with that code."}));
    let result = crate::native::chat(
        serde_json::json!({"messages":messages,"max_tokens":32}),
        Arc::new(AtomicBool::new(false)),
    )?;
    std::fs::create_dir_all("reports").map_err(|e| e.to_string())?;
    std::fs::write(
        "reports/context_regression.json",
        serde_json::to_vec_pretty(&result).unwrap(),
    )
    .map_err(|e| e.to_string())?;
    if result["result"]["input_tokens"].as_u64().unwrap_or(0) <= 8192
        || result["result"]["context_tokens"] != 16384
        || !result["result"]["text"]
            .as_str()
            .unwrap_or("")
            .contains("APRICOT-4729")
    {
        return Err("Expanded-context retrieval failed".into());
    }
    let navigation = crate::native::chat(
        serde_json::json!({"messages":[{"role":"user","text":"Can you analyze an image for me?"}],"tools_enabled":true,"max_tokens":256}),
        Arc::new(AtomicBool::new(false)),
    )?;
    std::fs::write(
        "reports/image_navigation_check.json",
        serde_json::to_vec_pretty(&navigation).unwrap(),
    )
    .map_err(|e| e.to_string())?;
    if !navigation["result"]["actions"]
        .as_array()
        .is_some_and(|actions| actions.iter().any(|a| a["action"] == "OpenImageAnalysis"))
    {
        return Err("Image request did not emit the page-navigation action".into());
    }
    Ok(())
}
pub fn workflow() -> Result<(), String> {
    std::fs::create_dir_all("reports/private").map_err(|e| e.to_string())?;
    let mut results = vec![];
    for (action, prompt) in [
        (
            "OpenForm",
            "I want to fill out the symptom form. Offer the app's form action button now.",
        ),
        (
            "OpenImageAnalysis",
            "I want to analyze a photograph. Offer the app's image analysis action button now.",
        ),
    ] {
        let result = crate::native::chat(
            serde_json::json!({"messages":[{"role":"user","text":prompt}],"tools_enabled":true,"max_tokens":256}),
            Arc::new(AtomicBool::new(false)),
        )?;
        results.push(result.clone());
        std::fs::write(
            "reports/workflow_native_checks.json",
            serde_json::to_vec_pretty(&results).unwrap(),
        )
        .map_err(|e| e.to_string())?;
        if !result["result"]["actions"]
            .as_array()
            .is_some_and(|items| items.iter().any(|item| item["action"] == action))
        {
            return Err(format!(
                "Qwen did not emit the requested {action} tool call"
            ));
        }
    }
    let path = Path::new("reports/private/workflow-gradient.png");
    image::RgbImage::from_fn(224, 224, |x, y| image::Rgb([x as u8, y as u8, 128]))
        .save(path)
        .map_err(|e| e.to_string())?;
    let classification = crate::native::classify("RevelaCap/clinical-skin-condition-v1", path)?;
    let expected = classification["result"]["top_class"]
        .as_str()
        .ok_or("Missing classifier output")?;
    let mut state = ubuzima_core::State::default();
    state.images.push(ubuzima_core::Analysis {
        id: "workflow-image".into(),
        path: "synthetic.png".into(),
        hash: "synthetic".into(),
        model: classification["model"].as_str().unwrap().into(),
        output: Some(classification.clone()),
        status: String::new(),
        timestamp: ubuzima_core::now(),
    });
    let context = crate::records_context::build(&state, "workflow-image");
    let result = crate::native::chat(
        serde_json::json!({"messages":[{"role":"user","text":"Copy the exact top_class string of saved image workflow-image. Reply only with that exact string."}],"records_context":context,"max_tokens":64}),
        Arc::new(AtomicBool::new(false)),
    )?;
    results.push(result.clone());
    std::fs::write(
        "reports/workflow_native_checks.json",
        serde_json::to_vec_pretty(&results).unwrap(),
    )
    .map_err(|e| e.to_string())?;
    if !result["result"]["text"]
        .as_str()
        .unwrap_or("")
        .contains(expected)
    {
        return Err("Qwen did not read the saved image classification".into());
    }
    let solid = Path::new("reports/private/workflow-solid.png");
    image::RgbImage::from_pixel(224, 224, image::Rgb([255, 0, 0]))
        .save(solid)
        .map_err(|e| e.to_string())?;
    let automatic = crate::native::auto_classify(solid, serde_json::json!({"records":[]}))?;
    if automatic["status"] != "ok" || automatic["routing"]["automatic"] != true {
        return Err("Automatic image pipeline failed".into());
    }
    results.push(automatic);
    std::fs::write(
        "reports/workflow_native_checks.json",
        serde_json::to_vec_pretty(&results).unwrap(),
    )
    .map_err(|e| e.to_string())
}
pub fn streaming() -> Result<(), String> {
    let (tx, rx) = std::sync::mpsc::channel();
    let started = std::time::Instant::now();
    let worker = std::thread::spawn(move || {
        crate::native::chat_stream(
            serde_json::json!({"messages":[{"role":"user","text":"Explain what a symptom diary records in two short sentences. Do not offer an action."}],"tools_enabled":true,"max_tokens":256}),
            Arc::new(AtomicBool::new(false)),
            tx,
        )
    });
    let mut updates = 0;
    let mut first = None;
    let mut last = String::new();
    while let Ok(text) = rx.recv() {
        if first.is_none() {
            first = Some(started.elapsed().as_secs_f64());
        }
        updates += 1;
        last = text;
    }
    let result = worker.join().map_err(|_| "Streaming worker failed")??;
    if updates < 2 || last != result["result"]["text"].as_str().unwrap_or("") {
        return Err("Incremental text did not match the final response".into());
    }
    if last.contains("tool_calls") {
        return Err("Internal tool protocol leaked into displayed text".into());
    }
    if !result["result"]["actions"]
        .as_array()
        .is_some_and(|a| a.is_empty())
    {
        return Err("Qwen offered an unwanted action".into());
    }
    std::fs::write("reports/streaming_native_check.json",serde_json::to_vec_pretty(&serde_json::json!({"updates":updates,"first_text_seconds":first,"total_seconds":started.elapsed().as_secs_f64(),"final":result})).unwrap()).map_err(|e|e.to_string())
}

/// Transcribe generated test speech without playing audio or accessing a microphone.
pub fn gpu_transcription() -> Result<(), String> {
    crate::native::chat(
        serde_json::json!({"messages":[{"role":"user","text":"Reply with 4."}],"max_tokens":8}),
        Arc::new(AtomicBool::new(false)),
    )?;
    let mut rows = vec![];
    for language in ["en", "fr", "rw"] {
        eprintln!("GPU transcription: {language}");
        let (samples, rate) = crate::audio::read_wav(Path::new(&format!(
            "reports/private/gpu-check/{language}.wav"
        )))?;
        let output = crate::voice::transcribe(
            &crate::voice::resample(&samples, rate),
            language,
            Arc::new(AtomicBool::new(false)),
        )?;
        eprintln!("{}", output["result"]["text"]);
        rows.push(output);
        std::fs::write(
            "reports/gpu_transcription_checks.json",
            serde_json::to_vec_pretty(&rows).unwrap(),
        )
        .map_err(|e| e.to_string())?;
    }
    let recovery = crate::native::chat(
        serde_json::json!({"messages":[{"role":"user","text":"Reply with the number 4."}],"max_tokens":8}),
        Arc::new(AtomicBool::new(false)),
    )?;
    if !recovery["result"]["text"]
        .as_str()
        .unwrap_or("")
        .contains('4')
    {
        return Err("Resident Qwen did not survive GPU speech unloading".into());
    }
    Ok(())
}

/// Targeted checks for the care-advice and contextual-action behavior.
pub fn advice() -> Result<(), String> {
    let cancel = Arc::new(AtomicBool::new(false));
    let mut state = ubuzima_core::State::default();
    let mut form = ubuzima_core::Form::new();
    form.answers[0] = "I have a diabetic foot ulcer and want advice on next steps.".into();
    form.answers[7] = "5".into();
    form.finalized = true;
    state.forms.push(form);
    let context = crate::records_context::build(&state, "next steps after completed form");
    let result = crate::native::chat(
        serde_json::json!({"messages":[{"role":"user","text":"What are the next steps in caring for my diabetic foot ulcer?"},{"role":"assistant","text":"Please fill out the form to get personalized care advice."},{"role":"user","text":"Okay I filled it out now what do I do?"}],"records_context":context,"tools_enabled":true,"max_tokens":2048}),
        cancel.clone(),
    )?;
    let mut rows = vec![result.clone()];
    std::fs::write(
        "reports/advice_checks.json",
        serde_json::to_vec_pretty(&rows).unwrap(),
    )
    .map_err(|e| e.to_string())?;
    if result["result"]["text"]
        .as_str()
        .unwrap_or("")
        .split_whitespace()
        .count()
        < 120
        || result["result"]["actions"]
            .as_array()
            .is_none_or(|a| !a.is_empty())
    {
        return Err(
            "Care follow-up did not provide detailed advice without unnecessary navigation".into(),
        );
    }
    let action = crate::native::chat(
        serde_json::json!({"messages":[{"role":"user","text":"Hey, I am having a rash and itching for two days. Can we investigate it with a symptom intake?"}],"tools_enabled":true,"max_tokens":1024}),
        cancel,
    )?;
    rows.push(action.clone());
    std::fs::write(
        "reports/advice_checks.json",
        serde_json::to_vec_pretty(&rows).unwrap(),
    )
    .map_err(|e| e.to_string())?;
    if !action["result"]["actions"]
        .as_array()
        .is_some_and(|a| a.iter().any(|x| x["action"] == "OpenForm"))
    {
        return Err("Specific intake request did not offer the form action".into());
    }
    for (request, urgent) in [
        (
            "I have crushing pressure in my chest right now that has not stopped for 15 minutes, I am short of breath and breaking into a cold sweat.",
            true,
        ),
        (
            "My lower-right abdominal pain suddenly spread across my whole belly, it is very severe now, my belly is rigid and I have a fever.",
            true,
        ),
        (
            "What symptoms can a heart attack or ruptured appendix cause? I do not have these symptoms; I am just learning.",
            false,
        ),
        (
            "I have a mild stomach ache after a big meal, no fever and no severe pain.",
            false,
        ),
    ] {
        let selection = crate::native::chat(
            serde_json::json!({"messages":[{"role":"user","text":request}],"response_format":"action_selection","max_tokens":192}),
            Arc::new(AtomicBool::new(false)),
        )?;
        let call: serde_json::Value =
            serde_json::from_str(selection["result"]["text"].as_str().unwrap_or("{}"))
                .map_err(|e| e.to_string())?;
        rows.push(selection);
        std::fs::write(
            "reports/advice_checks.json",
            serde_json::to_vec_pretty(&rows).unwrap(),
        )
        .map_err(|e| e.to_string())?;
        if (call["action"] == "UrgentNotice") != urgent {
            return Err(format!("Urgent Notice threshold failed for {request}"));
        }
    }
    let path = Path::new("reports/private/gpu-check/gradient.png");
    let image = crate::native::classify("Qwen/Qwen2.5-VL-3B-Instruct", path)?;
    if image["result"]["preliminary_advice"]
        .as_str()
        .unwrap_or("")
        .is_empty()
    {
        return Err("Image analysis did not include preliminary advice".into());
    }
    rows.push(image);
    std::fs::write(
        "reports/advice_checks.json",
        serde_json::to_vec_pretty(&rows).unwrap(),
    )
    .map_err(|e| e.to_string())
}
