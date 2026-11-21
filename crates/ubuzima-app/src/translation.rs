use super::*;
use tokenizers::Tokenizer;
struct Nllb {
    session: Option<Session>,
    tokenizer: Option<Tokenizer>,
}
impl InferenceBackend for Nllb {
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
        self.tokenizer = Some(
            Tokenizer::from_file(cache().join("nllb-tokenizer.json")).map_err(|e| e.to_string())?,
        );
        self.session = Some(
            crate::gpu::session_builder("nllb")?
                .commit_from_file(cache().join("nllb.onnx"))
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
        let source = input["source"].as_str().ok_or("Missing source")?;
        let target = input["target"].as_str().ok_or("Missing target")?;
        if source == target {
            return Err("Source and target languages must differ".into());
        }
        let allowed = ["eng_Latn", "fra_Latn", "kin_Latn"];
        if !allowed.contains(&source) || !allowed.contains(&target) {
            return Err("Unsupported language code".into());
        }
        if text.trim().is_empty() || text.len() > 4000 {
            return Err("Translation requires 1–4000 UTF-8 bytes".into());
        }
        let tokenizer = self.tokenizer.as_ref().ok_or("Tokenizer not loaded")?;
        let encoding = tokenizer.encode(text, false).map_err(|e| e.to_string())?;
        if encoding.len() > 254 {
            return Err(
                "Text exceeds 254-token input limit. Split the text before translating.".into(),
            );
        }
        let mut ids = vec![
            tokenizer
                .token_to_id(source)
                .ok_or("Missing source language token")? as i64,
        ];
        ids.extend(encoding.get_ids().iter().map(|x| *x as i64));
        ids.push(2);
        let target_id = tokenizer
            .token_to_id(target)
            .ok_or("Missing target language token")? as i64;
        let mut decoder = vec![2, target_id];
        let mut generated = vec![];
        let start = std::time::Instant::now();
        let session = self.session.as_mut().ok_or("Session not loaded")?;
        for _ in 0..64 {
            if cancel.load(Ordering::SeqCst) {
                return Err("Cancelled".into());
            }
            let source_tensor = Tensor::from_array(([1usize, ids.len()], ids.clone()))
                .map_err(|e| e.to_string())?;
            let attention = Tensor::from_array(([1usize, ids.len()], vec![1i64; ids.len()]))
                .map_err(|e| e.to_string())?;
            let target_tensor = Tensor::from_array(([1usize, decoder.len()], decoder.clone()))
                .map_err(|e| e.to_string())?;
            let output=session.run(ort::inputs!["input_ids"=>source_tensor,"attention_mask"=>attention,"decoder_input_ids"=>target_tensor]).map_err(|e|e.to_string())?;
            let (shape, logits) = output[0]
                .try_extract_tensor::<f32>()
                .map_err(|e| e.to_string())?;
            let vocab = *shape.last().ok_or("Missing logits shape")? as usize;
            if vocab == 0 || logits.len() < vocab {
                return Err("Invalid decoder logits".into());
            }
            let token = logits[logits.len() - vocab..]
                .iter()
                .enumerate()
                .max_by(|a, b| a.1.total_cmp(b.1))
                .ok_or("No logits")?
                .0 as i64;
            if token == 2 {
                break;
            }
            decoder.push(token);
            generated.push(token as u32);
        }
        let translated = tokenizer
            .decode(&generated, true)
            .map_err(|e| e.to_string())?;
        Ok(
            serde_json::json!({"task":"translation","model":"facebook/nllb-200-distilled-600M","model_revision":model_revision("facebook/nllb-200-distilled-600M"),"status":"ok","input_metadata":{"source_code":source,"target_code":target,"input_characters":text.chars().count(),"input_tokens":ids.len()},"result":{"translated_text":translated,"output_tokens":generated.len(),"back_translation":null},"timing":{"inference_seconds":start.elapsed().as_secs_f64()},"device":crate::gpu::device_label(),"warnings":["Automatic translation. Human clinical semantic review pending.","Full-forward greedy decoder; no KV cache. 64 output-token limit."]}),
        )
    }
    fn unload(&mut self) {
        self.session.take();
        self.tokenizer.take();
    }
}
pub fn translate(
    text: &str,
    source: &str,
    target: &str,
    cancel: std::sync::Arc<AtomicBool>,
) -> Result<serde_json::Value, String> {
    if source == target {
        return Err("Source and target languages must differ".into());
    }
    let _slot = super::specialist_slot()?;
    let mut manager = ModelManager::default();
    manager.cancel = cancel;
    manager.run(
        Box::new(Nllb {
            session: None,
            tokenizer: None,
        }),
        "nllb",
        serde_json::json!({"text":text,"source":source,"target":target}),
    )
}
