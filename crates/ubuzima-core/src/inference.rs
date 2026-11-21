use serde::{Deserialize, Serialize};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum Lifecycle {
    NotInstalled,
    Downloading,
    Installed,
    Converting,
    Ready,
    Loading,
    Loaded,
    Running,
    Unloading,
    Failed,
    Unsupported,
}
pub trait InferenceBackend: Send {
    fn load(&mut self, checkpoint: &str) -> Result<(), String>;
    fn infer(
        &mut self,
        input: serde_json::Value,
        cancel: &AtomicBool,
    ) -> Result<serde_json::Value, String>;
    fn unload(&mut self);
}
pub struct ModelManager {
    pub state: Lifecycle,
    active: Option<Box<dyn InferenceBackend>>,
    pub cancel: Arc<AtomicBool>,
}
impl Default for ModelManager {
    fn default() -> Self {
        Self {
            state: Lifecycle::NotInstalled,
            active: None,
            cancel: Arc::new(AtomicBool::new(false)),
        }
    }
}
impl ModelManager {
    pub fn run(
        &mut self,
        mut backend: Box<dyn InferenceBackend>,
        checkpoint: &str,
        input: serde_json::Value,
    ) -> Result<serde_json::Value, String> {
        self.unload();
        self.cancel.store(false, Ordering::SeqCst);
        self.state = Lifecycle::Loading;
        if let Err(e) = backend.load(checkpoint) {
            backend.unload();
            self.state = Lifecycle::Failed;
            return Err(e);
        }
        self.state = Lifecycle::Loaded;
        self.active = Some(backend);
        self.state = Lifecycle::Running;
        let output = self.active.as_mut().unwrap().infer(input, &self.cancel);
        self.unload();
        if output.is_err() {
            self.state = Lifecycle::Failed;
        } else {
            self.state = Lifecycle::Ready;
        }
        output
    }
    pub fn unload(&mut self) {
        self.state = Lifecycle::Unloading;
        if let Some(mut b) = self.active.take() {
            b.unload();
        }
        self.state = Lifecycle::NotInstalled;
    }
}
impl Drop for ModelManager {
    fn drop(&mut self) {
        self.unload();
    }
}
pub fn softmax(logits: &[f32]) -> Result<Vec<f32>, String> {
    if logits.is_empty() || logits.iter().any(|x| !x.is_finite()) {
        return Err("Invalid logits".into());
    }
    let m = logits.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let v: Vec<_> = logits.iter().map(|x| (x - m).exp()).collect();
    let sum: f32 = v.iter().sum();
    Ok(v.into_iter().map(|x| x / sum).collect())
}
pub fn ctc_collapse(ids: &[usize], blank: usize) -> Vec<usize> {
    let mut previous = None;
    ids.iter()
        .filter_map(|&id| {
            let keep = id != blank && previous != Some(id);
            previous = Some(id);
            keep.then_some(id)
        })
        .collect()
}
/// Levenshtein alignment counts. Empty reference has no defined WER.
pub fn word_error_rate(reference: &str, hypothesis: &str) -> (Option<f64>, usize, usize, usize) {
    let r: Vec<_> = reference.split_whitespace().collect();
    let h: Vec<_> = hypothesis.split_whitespace().collect();
    let mut d = vec![vec![(0usize, 0usize, 0usize, 0usize); h.len() + 1]; r.len() + 1];
    for (i, row) in d.iter_mut().enumerate() {
        row[0] = (i, 0, i, 0);
    }
    for (j, cell) in d[0].iter_mut().enumerate() {
        *cell = (j, 0, 0, j);
    }
    for i in 1..=r.len() {
        for j in 1..=h.len() {
            if r[i - 1] == h[j - 1] {
                d[i][j] = d[i - 1][j - 1];
            } else {
                let (c, s, x, y) = d[i - 1][j - 1];
                let sub = (c + 1, s + 1, x, y);
                let (c, s, x, y) = d[i - 1][j];
                let del = (c + 1, s, x + 1, y);
                let (c, s, x, y) = d[i][j - 1];
                let ins = (c + 1, s, x, y + 1);
                d[i][j] = [sub, del, ins].into_iter().min_by_key(|v| v.0).unwrap();
            }
        }
    }
    let (c, s, x, y) = d[r.len()][h.len()];
    ((!r.is_empty()).then(|| c as f64 / r.len() as f64), s, x, y)
}
pub fn mask_bounds(mask: &[bool], width: usize) -> Result<Option<[usize; 4]>, String> {
    if width == 0 || !mask.len().is_multiple_of(width) {
        return Err("Invalid mask".into());
    }
    let points: Vec<_> = mask
        .iter()
        .enumerate()
        .filter(|(_, v)| **v)
        .map(|(i, _)| (i % width, i / width))
        .collect();
    if points.is_empty() {
        return Ok(None);
    }
    Ok(Some([
        points.iter().map(|p| p.0).min().unwrap(),
        points.iter().map(|p| p.1).min().unwrap(),
        points.iter().map(|p| p.0).max().unwrap() + 1,
        points.iter().map(|p| p.1).max().unwrap() + 1,
    ]))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scores() {
        let p = softmax(&[1000., 1001., 1002.]).unwrap();
        assert!((p.iter().sum::<f32>() - 1.).abs() < 1e-6);
        assert!(softmax(&[f32::NAN]).is_err());
    }
    #[test]
    fn ctc() {
        assert_eq!(ctc_collapse(&[1, 1, 0, 1, 2, 2], 0), vec![1, 1, 2]);
    }
    #[test]
    fn bbox() {
        assert_eq!(
            mask_bounds(&[false, true, false, false, true, true], 3).unwrap(),
            Some([1, 0, 3, 2])
        );
    }
    #[test]
    fn wer_alignment() {
        assert_eq!(
            word_error_rate("no fever today", "no pain today"),
            (Some(1. / 3.), 1, 0, 0)
        );
        assert_eq!(
            word_error_rate("one two", "one two three"),
            (Some(0.5), 0, 0, 1)
        );
        assert_eq!(word_error_rate("one two", "one"), (Some(0.5), 0, 1, 0));
        assert_eq!(word_error_rate("", "one"), (None, 0, 0, 1));
    }
    #[test]
    fn model_sessions_do_not_overlap_and_failures_unload() {
        use std::sync::atomic::AtomicUsize;
        struct Probe {
            resident: Arc<AtomicUsize>,
            loaded: bool,
            fail: bool,
        }
        impl InferenceBackend for Probe {
            fn load(&mut self, _: &str) -> Result<(), String> {
                assert_eq!(self.resident.fetch_add(1, Ordering::SeqCst), 0);
                self.loaded = true;
                if self.fail {
                    Err("intentional load failure".into())
                } else {
                    Ok(())
                }
            }
            fn infer(
                &mut self,
                _: serde_json::Value,
                c: &AtomicBool,
            ) -> Result<serde_json::Value, String> {
                assert_eq!(self.resident.load(Ordering::SeqCst), 1);
                if c.load(Ordering::SeqCst) {
                    Err("Cancelled".into())
                } else {
                    Ok(serde_json::Value::Null)
                }
            }
            fn unload(&mut self) {
                if self.loaded {
                    assert_eq!(self.resident.fetch_sub(1, Ordering::SeqCst), 1);
                    self.loaded = false;
                }
            }
        }
        let count = Arc::new(AtomicUsize::new(0));
        let mut manager = ModelManager::default();
        for fail in [false, false, true, false] {
            let result = manager.run(
                Box::new(Probe {
                    resident: count.clone(),
                    loaded: false,
                    fail,
                }),
                "lifecycle-test",
                serde_json::Value::Null,
            );
            assert_eq!(result.is_err(), fail);
            assert_eq!(count.load(Ordering::SeqCst), 0);
        }
    }
}
