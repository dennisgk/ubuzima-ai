use super::*;
use std::io::Write;
struct Tts {
    session: Option<Session>,
    vocab: serde_json::Value,
}
impl InferenceBackend for Tts {
    fn load(&mut self, _: &str) -> Result<(), String> {
        let dll = std::env::var_os("ORT_DYLIB_PATH")
            .map(PathBuf::from)
            .or_else(|| {
                std::env::current_exe()
                    .ok()
                    .map(|p| p.with_file_name("onnxruntime.dll"))
            })
            .ok_or("Missing ONNX Runtime")?;
        if !dll.exists() {
            return Err("Missing ONNX Runtime library".into());
        }
        ort::init_from(dll.to_string_lossy())
            .with_telemetry(false)
            .commit()
            .map_err(|e| e.to_string())?;
        self.vocab = serde_json::from_slice(
            &std::fs::read(cache().join("mms-tts-tokenizer.json")).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        self.session = Some(
            crate::gpu::session_builder("mms-tts")?
                .commit_from_file(cache().join("mms-tts.onnx"))
                .map_err(|e| e.to_string())?,
        );
        Ok(())
    }
    fn infer(
        &mut self,
        input: serde_json::Value,
        cancel: &AtomicBool,
    ) -> Result<serde_json::Value, String> {
        let text = input["text"].as_str().ok_or("Missing text")?;
        if text.chars().count() > 300 {
            if text.chars().count() > 4000 {
                return Err("Speech exceeds 4000 characters".into());
            }
            let start = std::time::Instant::now();
            let path = input["output"].as_str().ok_or("No speech output path")?;
            let mut chunks = vec![];
            let mut chunk = String::new();
            for ch in text.chars() {
                chunk.push(ch);
                if chunk.chars().count() >= 240
                    && (ch.is_whitespace() || chunk.chars().count() >= 280)
                {
                    chunks.push(std::mem::take(&mut chunk));
                }
            }
            if !chunk.is_empty() {
                chunks.push(chunk);
            }
            let mut audio = vec![];
            let mut result = serde_json::Value::Null;
            for chunk in &chunks {
                result = self.infer(serde_json::json!({"text":chunk,"output":path}), cancel)?;
                let (wave, rate) = crate::audio::read_wav(Path::new(path))?;
                if rate != 16000 {
                    return Err("Unexpected speech sample rate".into());
                }
                audio.extend(wave);
                audio.extend(std::iter::repeat_n(0., 2400));
            }
            crate::audio::write_wav(Path::new(path), &audio, 16000)?;
            result["result"]["duration_seconds"] = serde_json::json!(audio.len() as f64 / 16000.);
            result["timing"]["inference_seconds"] =
                serde_json::json!(start.elapsed().as_secs_f64());
            result["input_metadata"] = serde_json::json!({"characters":text.chars().count(),"chunks":chunks.len(),"seed":1234});
            return Ok(result);
        }
        let vocab = &self.vocab["vocab"];
        let normalized: String = text
            .to_lowercase()
            .chars()
            .filter(|c| vocab.get(c.to_string()).is_some())
            .collect();
        let normalized = normalized.trim();
        if normalized.is_empty() {
            return Err("No supported Kinyarwanda characters".into());
        }
        let mut ids = vec![0i64];
        for c in normalized.chars() {
            ids.push(
                vocab[&c.to_string()]
                    .as_i64()
                    .ok_or("Missing vocabulary character")?,
            );
            ids.push(0);
        }
        if cancel.load(Ordering::SeqCst) {
            return Err("Cancelled".into());
        }
        let start = std::time::Instant::now();
        let input_ids =
            Tensor::from_array(([1usize, ids.len()], ids.clone())).map_err(|e| e.to_string())?;
        let attention = Tensor::from_array(([1usize, ids.len()], vec![1i64; ids.len()]))
            .map_err(|e| e.to_string())?;
        let output = self
            .session
            .as_mut()
            .ok_or("Not loaded")?
            .run(ort::inputs!["input_ids"=>input_ids,"attention_mask"=>attention])
            .map_err(|e| e.to_string())?;
        let (_, wave) = output[0]
            .try_extract_tensor::<f32>()
            .map_err(|e| e.to_string())?;
        if wave.is_empty() || wave.len() > 16000 * 60 || wave.iter().any(|x| !x.is_finite()) {
            return Err("Invalid synthesized waveform".into());
        }
        if cancel.load(Ordering::SeqCst) {
            return Err("Cancelled".into());
        }
        let path = input["output"].as_str().ok_or("No output path")?;
        let bytes = (wave.len() * 2) as u32;
        let mut file = std::fs::File::create(path).map_err(|e| e.to_string())?;
        let mut wav = Vec::with_capacity(44 + bytes as usize);
        wav.extend_from_slice(b"RIFF");
        wav.extend_from_slice(&(36 + bytes).to_le_bytes());
        wav.extend_from_slice(b"WAVEfmt ");
        wav.extend_from_slice(&16u32.to_le_bytes());
        wav.extend_from_slice(&1u16.to_le_bytes());
        wav.extend_from_slice(&1u16.to_le_bytes());
        wav.extend_from_slice(&16000u32.to_le_bytes());
        wav.extend_from_slice(&32000u32.to_le_bytes());
        wav.extend_from_slice(&2u16.to_le_bytes());
        wav.extend_from_slice(&16u16.to_le_bytes());
        wav.extend_from_slice(b"data");
        wav.extend_from_slice(&bytes.to_le_bytes());
        for sample in wave {
            wav.extend_from_slice(&((sample.clamp(-1., 1.) * 32767.) as i16).to_le_bytes());
        }
        file.write_all(&wav).map_err(|e| e.to_string())?;
        let duration = wave.len() as f64 / 16000.;
        let seconds = start.elapsed().as_secs_f64();
        Ok(
            serde_json::json!({"task":"tts","model":"facebook/mms-tts-kin","model_revision":model_revision("facebook/mms-tts-kin"),"status":"ok","input_metadata":{"characters":text.chars().count(),"seed":1234,"token_ids":ids},"result":{"audio_file":path,"sample_rate_hz":16000,"duration_seconds":duration},"timing":{"inference_seconds":seconds,"real_time_factor":seconds/duration},"device":crate::gpu::device_label(),"warnings":["Listening review and source stochastic waveform parity pending.","This export supports fixed seed 1234 only."]}),
        )
    }
    fn unload(&mut self) {
        self.session.take();
    }
}
pub fn synthesize(
    text: &str,
    path: &Path,
    cancel: std::sync::Arc<AtomicBool>,
) -> Result<serde_json::Value, String> {
    let _slot = super::specialist_slot()?;
    let mut manager = ModelManager::default();
    manager.cancel = cancel;
    manager.run(
        Box::new(Tts {
            session: None,
            vocab: serde_json::Value::Null,
        }),
        "mms-tts-kin",
        serde_json::json!({"text":text,"output":path}),
    )
}
