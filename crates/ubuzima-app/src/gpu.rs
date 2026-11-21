//! Shared GPU execution policy for every installed ONNX model.
use ort::session::{Session, builder::SessionBuilder};
#[cfg(windows)]
fn adapter() -> Result<(i32, String), String> {
    static ADAPTER: std::sync::OnceLock<Result<(i32, String), String>> = std::sync::OnceLock::new();
    ADAPTER
        .get_or_init(|| unsafe {
            use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, IDXGIFactory1};
            let factory: IDXGIFactory1 = CreateDXGIFactory1().map_err(|e| e.to_string())?;
            let mut candidates = vec![];
            let mut i = 0;
            while let Ok(device) = factory.EnumAdapters1(i) {
                let desc = device.GetDesc1().map_err(|e| e.to_string())?;
                if desc.Flags & 2 == 0 {
                    let len = desc
                        .Description
                        .iter()
                        .position(|c| *c == 0)
                        .unwrap_or(desc.Description.len());
                    candidates.push((
                        (desc.VendorId == 0x10de, desc.DedicatedVideoMemory),
                        i as i32,
                        String::from_utf16_lossy(&desc.Description[..len]),
                    ));
                }
                i += 1;
            }
            candidates.sort_by(|a, b| b.0.cmp(&a.0));
            candidates
                .into_iter()
                .next()
                .map(|(_, i, name)| (i, name))
                .ok_or("No DirectX GPU adapter found".into())
        })
        .clone()
}
pub fn device_label() -> String {
    #[cfg(windows)]
    {
        format!(
            "GPU / DirectML / {}",
            adapter().map(|(_, name)| name).unwrap_or_default()
        )
    }
    #[cfg(not(windows))]
    {
        "GPU backend unavailable".into()
    }
}
pub fn session_builder(name: &str) -> Result<SessionBuilder, String> {
    #[cfg(windows)]
    {
        use ort::execution_providers::DirectMLExecutionProvider;
        let (index, _) = adapter()?;
        let mut builder = Session::builder()
            .map_err(|e| e.to_string())?
            .with_execution_providers([DirectMLExecutionProvider::default()
                .with_device_id(index)
                .build()
                .error_on_failure()])
            .map_err(|e| e.to_string())?
            .with_memory_pattern(false)
            .map_err(|e| e.to_string())?
            .with_parallel_execution(false)
            .map_err(|e| e.to_string())?
            .with_intra_threads(4)
            .map_err(|e| e.to_string())?;
        // Optional CLI diagnostics record operator placement, never input tensors.
        if let Some(folder) = std::env::var_os("UBUZIMA_ORT_PROFILE") {
            static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
            let folder = std::path::PathBuf::from(folder);
            std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
            let id = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let name: String = name
                .chars()
                .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
                .collect();
            builder = builder
                .with_profiling(folder.join(format!("{name}-{id}")))
                .map_err(|e| e.to_string())?;
        }
        Ok(builder)
    }
    #[cfg(not(windows))]
    {
        let _ = name;
        Err("GPU execution is not configured for this platform".into())
    }
}
