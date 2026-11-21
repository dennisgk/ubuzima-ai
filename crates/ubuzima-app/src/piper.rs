//! Local EN/FR neural voices. Original Piper phoneme protocol, native ORT.
use ort::value::Tensor;
use std::{
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};
use unicode_normalization::UnicodeNormalization;

fn phonemes(text: &str, voice: &str) -> Result<Vec<Vec<char>>, String> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _lock = LOCK.lock().map_err(|e| e.to_string())?;
    let root = std::env::current_exe()
        .map_err(|e| e.to_string())?
        .parent()
        .ok_or("Missing runtime directory")?
        .to_path_buf();
    type Init = unsafe extern "C" fn(i32, i32, *const std::ffi::c_char, i32) -> i32;
    type Voice = unsafe extern "C" fn(*const std::ffi::c_char) -> i32;
    type Phonemes = unsafe extern "C" fn(
        *mut *const std::ffi::c_void,
        i32,
        i32,
        *mut i32,
    ) -> *const std::ffi::c_char;
    type End = unsafe extern "C" fn() -> i32;
    let library = unsafe { libloading::Library::new(root.join("espeak-ng.dll")) }
        .map_err(|e| e.to_string())?;
    let mut sentences: Vec<Vec<char>> = vec![vec![]];
    unsafe {
        let init: libloading::Symbol<Init> = library
            .get(b"espeak_Initialize\0")
            .map_err(|e| e.to_string())?;
        let set_voice: libloading::Symbol<Voice> = library
            .get(b"espeak_SetVoiceByName\0")
            .map_err(|e| e.to_string())?;
        let convert: libloading::Symbol<Phonemes> = library
            .get(b"espeak_TextToPhonemesWithTerminator\0")
            .map_err(|e| e.to_string())?;
        let end: libloading::Symbol<End> = library
            .get(b"espeak_Terminate\0")
            .map_err(|e| e.to_string())?;
        let data = std::ffi::CString::new(root.join("espeak-ng-data").to_string_lossy().as_bytes())
            .map_err(|e| e.to_string())?;
        if init(2, 0, data.as_ptr(), 0) < 0 {
            return Err("Could not initialize the phonemizer".into());
        }
        let voice = std::ffi::CString::new(voice).map_err(|e| e.to_string())?;
        if set_voice(voice.as_ptr()) != 0 {
            end();
            return Err("Voice phonemizer not installed".into());
        }
        let input = std::ffi::CString::new(text).map_err(|e| e.to_string())?;
        let mut pointer = input.as_ptr() as *const std::ffi::c_void;
        while !pointer.is_null() {
            let before = pointer;
            let mut terminator = 0;
            let output = convert(&mut pointer, 1, 2, &mut terminator);
            if output.is_null() {
                end();
                return Err("Phonemizer returned no output".into());
            }
            let clause = std::ffi::CStr::from_ptr(output).to_string_lossy();
            let current = sentences.last_mut().unwrap();
            let mut flag = false;
            for ch in clause.nfd() {
                if ch == '(' {
                    flag = true;
                } else if ch == ')' {
                    flag = false;
                } else if !flag {
                    current.push(ch);
                }
            }
            match terminator & 0x000f_ffff {
                0x80028 => current.push('.'),
                0x82028 => current.push('?'),
                0x8302d => current.push('!'),
                0x41014 => current.extend([',', ' ']),
                0x4001e => current.extend([':', ' ']),
                0x4101e => current.extend([';', ' ']),
                _ => {}
            }
            if terminator & 0x80000 != 0 && !pointer.is_null() {
                sentences.push(vec![]);
            }
            if before == pointer {
                break;
            }
        }
        end();
    }
    sentences.retain(|s| !s.is_empty());
    if sentences.is_empty() {
        return Err("No speakable text".into());
    }
    Ok(sentences)
}
pub fn synthesize(
    text: &str,
    language: &str,
    path: &Path,
    cancel: Arc<AtomicBool>,
) -> Result<serde_json::Value, String> {
    let _slot = crate::native::specialist_slot()?;
    if !["en", "fr"].contains(&language) {
        return Err("Unsupported voice language".into());
    }
    if text.trim().is_empty() || text.chars().count() > 4000 {
        return Err("Speech text must contain 1–4000 characters".into());
    }
    let root = crate::native::model_cache().join("piper");
    let config: serde_json::Value = serde_json::from_slice(
        &std::fs::read(root.join(format!("{language}.onnx.json"))).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    let manifest: serde_json::Value = serde_json::from_slice(
        &std::fs::read(root.join("manifest.json")).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    let sentences = phonemes(
        text,
        config["espeak"]["voice"]
            .as_str()
            .ok_or("Missing voice language")?,
    )?;
    let dll = std::env::current_exe()
        .map_err(|e| e.to_string())?
        .with_file_name("onnxruntime.dll");
    ort::init_from(dll.to_string_lossy())
        .with_telemetry(false)
        .commit()
        .map_err(|e| e.to_string())?;
    let mut session = crate::gpu::session_builder(language)?
        .commit_from_file(root.join(format!("{language}.onnx")))
        .map_err(|e| e.to_string())?;
    let map = config["phoneme_id_map"]
        .as_object()
        .ok_or("Missing phoneme mapping")?;
    let lookup = |ch: char| -> Result<Vec<i64>, String> {
        map.get(&ch.to_string())
            .and_then(|v| v.as_array())
            .ok_or_else(|| format!("Unknown voice phoneme: {ch}"))?
            .iter()
            .map(|v| v.as_i64().ok_or("Invalid phoneme id".into()))
            .collect()
    };
    let pad = lookup('_')?;
    let mut wave = vec![];
    let started = std::time::Instant::now();
    for sentence in sentences {
        if cancel.load(Ordering::SeqCst) {
            return Err("Cancelled".into());
        }
        let mut ids = lookup('^')?;
        ids.extend_from_slice(&pad);
        for ch in sentence {
            if let Some(values) = map.get(&ch.to_string()).and_then(|v| v.as_array()) {
                ids.extend(values.iter().filter_map(|v| v.as_i64()));
                ids.extend_from_slice(&pad);
            }
        }
        ids.extend(lookup('$')?);
        let count = ids.len();
        let input = Tensor::from_array(([1usize, count], ids)).map_err(|e| e.to_string())?;
        let lengths =
            Tensor::from_array(([1usize], vec![count as i64])).map_err(|e| e.to_string())?;
        let scales = Tensor::from_array((
            [3usize],
            vec![
                config["inference"]["noise_scale"].as_f64().unwrap_or(0.667) as f32,
                config["inference"]["length_scale"].as_f64().unwrap_or(1.) as f32,
                config["inference"]["noise_w"].as_f64().unwrap_or(0.8) as f32,
            ],
        ))
        .map_err(|e| e.to_string())?;
        let output = session
            .run(ort::inputs!["input"=>input,"input_lengths"=>lengths,"scales"=>scales])
            .map_err(|e| e.to_string())?;
        let (_, audio) = output[0]
            .try_extract_tensor::<f32>()
            .map_err(|e| e.to_string())?;
        if audio.is_empty() || audio.iter().any(|x| !x.is_finite()) {
            return Err("Voice generated an invalid waveform".into());
        }
        wave.extend_from_slice(audio);
        if wave.len() > 22050 * 300 {
            return Err("Speech exceeds five minutes".into());
        }
        wave.extend(std::iter::repeat_n(0., 4410));
    }
    let rate = config["audio"]["sample_rate"]
        .as_u64()
        .ok_or("Missing voice sample rate")? as u32;
    crate::audio::write_wav(path, &wave, rate)?;
    Ok(
        serde_json::json!({"task":"tts","status":"ok","model":format!("Piper/{language}"),"model_revision":manifest["revision"],"device":crate::gpu::device_label(),"result":{"audio_file":path,"sample_rate_hz":rate,"duration_seconds":wave.len()as f64/rate as f64},"timing":{"inference_seconds":started.elapsed().as_secs_f64()}}),
    )
}
