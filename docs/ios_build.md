# iOS build handoff

This target is prepared on Windows and has **not been compiled, signed or run with Xcode**. It uses the same Rust egui-material3 UI, eframe/winit and wgpu Metal; there is no SwiftUI replacement. eframe 0.33.3 source includes iOS-specific event-loop paths and suppresses desktop window-position restoration on iOS. The desktop rfd and dynamically loaded ONNX dependencies are excluded with target gates.

On an Apple Silicon Mac, install full Xcode and command-line tools, select Xcode in `xcode-select`, install stable Rust and XcodeGen (`brew install xcodegen`). Clone this source repository and run:

```sh
bash scripts/build_ios.sh
```

The script adds `aarch64-apple-ios`, builds the Rust static library and generates an Xcode application project from `apps/ios/project.yml`. The Objective-C main calls Rust on the main thread; winit owns UIApplication launch and the render surface. Select your own signing team in Xcode, replace `org.example.ubuzimaai` with your bundle identifier, select an iPhone 16 and build. No signing identity or Team ID is fabricated. `bash scripts/build_ios.sh --unsigned` attempts an unsigned SDK build for CI. Device signing and validation remain Mac-only.

The app icon is rasterized from the supplied SVG. The plist declares portrait/full-screen launch and camera, photo-library, microphone and speech purposes. Objective-C observers supply keyboard occlusion and actual safe-area insets to Rust. These require physical-device testing, particularly against any insets already applied by winit/egui; do not assume additive insets are correct until verified.

The current iOS target has no functioning camera/gallery/audio/speech adapters or native model import picker. The sandbox model installation path and secure import API are not finished. Inference is explicitly unavailable for ONNX on iOS until an iOS static ONNX Runtime build is linked and tested; the Windows DLL must never be copied to an IPA. The optional llama feature is currently CPU-focused and not enabled for this target; Metal linking, memory caps and model installation need validation before device inference can be claimed. Prepared project configuration does not mean a complete or device-ready iOS application.

Do not bundle model-cache, developer credentials, SQLite files, screenshots or benchmark fixtures. Models need separate installation after legitimate license/access acceptance. Windows artifacts in model-cache/mobile include ONNX sidecars/external data and Qwen GGUF plus projector. Preserve their hashes and exact revisions when transferring; copying just a small NLLB ONNX graph without its external tensor files will fail.

The simulator is not configured as a verified target. Add aarch64-apple-ios-sim and adjust the library search path/build script together if testing a simulator. Medical prototype permissions and Apple distribution requirements must be reviewed before release.
