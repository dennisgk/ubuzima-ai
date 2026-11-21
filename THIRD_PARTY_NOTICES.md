# Third party notices

Rust dependency license identifiers and pinned versions are inventoried in `reports/dependency_licenses.json`; Cargo.lock identifies the exact resolved sources. This metadata scan is not a completed distribution compliance audit.

The shared UI uses egui-material3 (MIT OR Apache-2.0), egui/eframe/wgpu/winit under their published licenses. egui bundles its default font assets; their license notices remain in the upstream crates. No Google-font download is performed by the running app. llama-cpp-2 and its llama.cpp/ggml native code retain their upstream license requirements. ONNX Runtime's Windows DLL is loaded in process and requires the upstream Microsoft MIT license/third-party notices when distributed. Converter tools are development-only; in particular Ultralytics licensing is separate from the model repository's stated MIT license. This project does not claim that model-card licenses settle dataset or clinical-use rights.

`assets/logo.svg` is the user-supplied project artwork, preserved as provided. No license/author metadata was found in the SVG; distribution authorization must come from the artwork owner. App icons derive from this SVG. The custom Material theme JSON derives from the egui-material3 theme example with Ubuzima color changes.

Every model's source license is captured from the Hugging Face card in `model-manifests/models.json`. Gated access was not bypassed. Model caches and original license files are not committed; retain the license/card when installing artifacts separately.

The two development-only Diddoe CNN architecture modules were extracted from the original MIT-licensed notebooks at commit faef00b934ee993be707b40f0cf0021420deedcc, https://github.com/deettoh/skin-lesion-classification. Copyright (c) 2025-2026 Jay Hu. The complete notice is retained in `licenses/diddoe-MIT.txt`.

Lucide SVG icons are vendored at the revision recorded in `assets/icons/lucide/source.json`; ISC notice retained in `licenses/lucide-ISC.txt`. Inter is vendored from Google Fonts at `assets/fonts/source.json`; SIL Open Font License retained in `licenses/Inter-OFL.txt`. Neither fonts nor icons require network access at runtime.

Native speech uses whisper.cpp (MIT), OpenAI Whisper filter assets (MIT), and CPAL (Apache-2.0). Piper voice cards, source revision and hashes are retained in model-cache/mobile/piper. The eSpeak NG runtime is GPL-3.0; keep its license/source obligations when redistributing. Piper phonemization protocol derives from the MIT-licensed piper-phonemize source; its full notice is retained in licenses/piper-phonemize-MIT.txt. English/French synthesis is local Piper ONNX, not a hosted API or a claim that Windows SAPI language packs were installed.
