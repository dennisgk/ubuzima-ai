//! Compile the native exception boundary for multimodal evaluation.
fn main() {
    if std::env::var_os("CARGO_FEATURE_MTMD").is_some() {
        cc::Build::new().cpp(true).file("mtmd-guard.cpp").flag_if_supported("/EHsc").compile("ubuzima_mtmd_guard");
        println!("cargo:rerun-if-changed=mtmd-guard.cpp");
    }
}
