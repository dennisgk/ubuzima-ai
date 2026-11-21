//! User-triggered WASAPI capture and native, in-process Whisper transcription.
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::borrow::Cow;
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};

pub struct Recorder {
    stream: cpal::Stream,
    samples: Arc<Mutex<Vec<f32>>>,
    error: Arc<Mutex<Option<String>>>,
    rate: u32,
    started: std::time::Instant,
}
impl Recorder {
    pub fn start() -> Result<Self, String> {
        let device = cpal::default_host()
            .default_input_device()
            .ok_or("No microphone input device found")?;
        let supported = device.default_input_config().map_err(|e| e.to_string())?;
        let config: cpal::StreamConfig = supported.clone().into();
        let rate = config.sample_rate.0;
        let channels = config.channels as usize;
        let samples = Arc::new(Mutex::new(Vec::new()));
        let error = Arc::new(Mutex::new(None));
        let max = rate as usize * 120;
        macro_rules! stream {
            ($ty:ty,$convert:expr) => {{
                let capture = samples.clone();
                let failures = error.clone();
                device
                    .build_input_stream(
                        &config,
                        move |input: &[$ty], _| {
                            if let Ok(mut out) = capture.lock() {
                                for frame in input.chunks_exact(channels) {
                                    if out.len() >= max {
                                        break;
                                    }
                                    let value = frame.iter().map(|s| ($convert)(*s)).sum::<f32>()
                                        / channels as f32;
                                    out.push(value.clamp(-1., 1.));
                                }
                            }
                        },
                        move |e| {
                            if let Ok(mut slot) = failures.lock() {
                                *slot = Some(e.to_string());
                            }
                        },
                        None,
                    )
                    .map_err(|e| e.to_string())?
            }};
        }
        let stream = match supported.sample_format() {
            cpal::SampleFormat::F32 => stream!(f32, |x: f32| x),
            cpal::SampleFormat::I16 => stream!(i16, |x: i16| x as f32 / 32768.),
            cpal::SampleFormat::I32 => stream!(i32, |x: i32| x as f32 / 2147483648.),
            cpal::SampleFormat::F64 => stream!(f64, |x: f64| x as f32),
            cpal::SampleFormat::U16 => stream!(u16, |x: u16| (x as f32 - 32768.) / 32768.),
            format => return Err(format!("Unsupported microphone sample format: {format:?}")),
        };
        stream.play().map_err(|e| e.to_string())?;
        Ok(Self {
            stream,
            samples,
            error,
            rate,
            started: std::time::Instant::now(),
        })
    }
    pub fn elapsed(&self) -> f32 {
        self.started.elapsed().as_secs_f32()
    }
    pub fn finish(self) -> Result<Vec<f32>, String> {
        drop(self.stream);
        if let Some(error) = self.error.lock().map_err(|e| e.to_string())?.take() {
            return Err(error);
        }
        let samples = self.samples.lock().map_err(|e| e.to_string())?;
        if samples.is_empty() {
            return Err("No audio received. Check the Windows microphone input.".into());
        }
        let peak = samples.iter().fold(0f32, |p, s| p.max(s.abs()));
        if peak < 0.001 {
            return Err("No speech captured. Check the microphone input level.".into());
        }
        Ok(resample(&samples, self.rate))
    }
}
pub fn resample(input: &[f32], rate: u32) -> Vec<f32> {
    if rate == 16000 {
        return input.to_vec();
    }
    if input.is_empty() || rate == 0 {
        return vec![];
    }
    let n = ((input.len() as u64 * 16000 / rate as u64) as usize).max(1);
    (0..n)
        .map(|i| {
            let pos = i as f64 * rate as f64 / 16000.;
            let a = pos as usize;
            let f = (pos - a as f64) as f32;
            let left = input[a.min(input.len() - 1)];
            let right = input[(a + 1).min(input.len() - 1)];
            left + (right - left) * f
        })
        .collect()
}

fn pad_short_clip(samples: &[f32]) -> Cow<'_, [f32]> {
    // Give whisper.cpp at least 250 ms at 16 kHz, above its 100 ms minimum.
    const MIN_SAMPLES: usize = 4_000;
    if samples.len() >= MIN_SAMPLES {
        return Cow::Borrowed(samples);
    }
    let mut padded = vec![0.0; MIN_SAMPLES];
    padded[..samples.len()].copy_from_slice(samples);
    Cow::Owned(padded)
}

pub fn transcribe(
    samples: &[f32],
    language: &str,
    cancel: Arc<AtomicBool>,
) -> Result<serde_json::Value, String> {
    let _slot = crate::native::specialist_slot()?;
    if samples.is_empty() || samples.len() > 16000 * 120 || samples.iter().any(|x| !x.is_finite()) {
        return Err("Invalid recording samples".into());
    }
    if cancel.load(Ordering::SeqCst) {
        return Err("Cancelled".into());
    }
    let dll = std::env::current_exe()
        .map_err(|e| e.to_string())?
        .with_file_name("ubuzima-whisper.dll");
    let model_name = if language == "rw" {
        "whisper-kin"
    } else {
        "whisper-turbo"
    };
    let model = crate::native::model_cache().join(format!("{model_name}.bin"));
    let model =
        std::ffi::CString::new(model.to_string_lossy().as_bytes()).map_err(|e| e.to_string())?;
    let proxy = match language {
        "rw" => "sw",
        "en" => "en",
        "fr" => "fr",
        _ => return Err("Unsupported transcription language".into()),
    };
    let lang = std::ffi::CString::new(proxy).unwrap();
    let mut out = vec![0u8; 65536];
    let mut error = vec![0u8; 2048];
    type Transcribe = unsafe extern "C" fn(
        *const std::ffi::c_char,
        *const f32,
        i32,
        *const std::ffi::c_char,
        unsafe extern "C" fn(*mut std::ffi::c_void) -> bool,
        *mut std::ffi::c_void,
        *mut u8,
        usize,
        *mut u8,
        usize,
    ) -> i32;
    unsafe extern "C" fn aborted(data: *mut std::ffi::c_void) -> bool {
        unsafe { (*(data as *const AtomicBool)).load(Ordering::SeqCst) }
    }
    let started = std::time::Instant::now();
    let decoder_samples = pad_short_clip(samples);
    let length = unsafe {
        let library = libloading::Library::new(dll)
            .map_err(|e| format!("Could not load native speech runtime: {e}"))?;
        let run: libloading::Symbol<Transcribe> = library
            .get(b"ubuzima_transcribe\0")
            .map_err(|e| e.to_string())?;
        run(
            model.as_ptr(),
            decoder_samples.as_ptr(),
            decoder_samples.len() as i32,
            lang.as_ptr(),
            aborted,
            Arc::as_ptr(&cancel) as *mut _,
            out.as_mut_ptr(),
            out.len(),
            error.as_mut_ptr(),
            error.len(),
        )
    };
    if length < 0 {
        return Err(String::from_utf8_lossy(
            &error[..error.iter().position(|b| *b == 0).unwrap_or(error.len())],
        )
        .into_owned());
    }
    let text = String::from_utf8_lossy(&out[..length as usize])
        .trim()
        .to_string();
    if text.is_empty() {
        return Err("No speech was recognized".into());
    }
    let metadata: serde_json::Value = serde_json::from_slice(
        &std::fs::read(crate::native::model_cache().join(format!("{model_name}.json")))
            .map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    Ok(
        serde_json::json!({"task":"asr","status":"ok","model":metadata["model"],"model_revision":metadata["revision"],"device":"GPU / CUDA / whisper.cpp in process","input_metadata":{"sample_rate_hz":16000,"duration_seconds":samples.len()as f64/16000.,"language":language,"decoder_language":proxy},"result":{"text":text},"timing":{"inference_seconds":started.elapsed().as_secs_f64()}}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_clip_keeps_captured_audio_and_appends_silence() {
        let clip = [0.2, -0.3];
        let padded = pad_short_clip(&clip);
        assert_eq!(padded.len(), 4_000);
        assert_eq!(&padded[..clip.len()], &clip);
        assert!(padded[clip.len()..].iter().all(|&sample| sample == 0.0));
        assert!(matches!(pad_short_clip(&[0.1; 4_000]), Cow::Borrowed(_)));
    }
}
