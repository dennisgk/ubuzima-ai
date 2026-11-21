# Ubuzima AI

Ubuzima AI is a local-first health guidance app built for settings where internet access is unreliable. It brings symptom conversations, photo analysis, structured health records, and voice tools together in English, French, and Kinyarwanda. The Windows app runs inference on the device and can be used offline once its models are installed.

[Watch the demo](DEMO.mp4)

## What you can do

- **Ask about symptoms and next steps.** Qwen streams preliminary guidance, can use relevant saved forms and image findings, and offers contextual actions when they fit the conversation.
- **Analyze a photo.** Import a photo to run the default RevelaCap skin-condition classifier. Use **More info** to choose another installed classifier, review the model output, or rerun the analysis. Qwen can add observations and practical next steps.
- **Keep an OPQRSTAA symptom record.** Record when symptoms started, what changes them, and how they feel. Save, revisit, and export your entries.
- **Speak, listen, and translate.** Dictate into editable drafts, listen to replies, and translate text between English, French, and Kinyarwanda.

The app provides preliminary guidance. Image findings and model replies need clinical review before they are used to make medical decisions.

## Run on Windows

Install Rust, Python, CMake, and the Visual Studio C++ Build Tools. The tested GPU setup uses an NVIDIA RTX 4070 Laptop GPU. From the repository root in PowerShell:

```powershell
.scriptssetup_windows.ps1
.scriptslaunch_windows.ps1
```

Setup prepares the available model artifacts and GPU runtimes, builds the release executable, and runs inference checks. Model downloads require internet access and sufficient disk space. Checkpoint access and licensing vary by provider. The [model manifest](model-manifests/models.json) records the sources and revisions.

Once the dependencies and models are installed, you can also build and launch with Cargo:

```powershell
cargo run --release -p ubuzima-windows --features ubuzima-app/llama
```

To launch the existing build directly, run **target/release/ubuzima-windows.exe**. Keep its runtime DLLs in the same folder.

## Local data and models

Chats, forms, photos, and audio are stored under **%LOCALAPPDATA%\UbuzimaAI** by default. To use a separate workspace, run the launch script with **-DataPath**. The local database is currently unencrypted. Imported photos are re-encoded to remove EXIF metadata.

Models are installed separately under **model-cache/**. You can set **UBUZIMA_MODEL_CACHE** to point the app at another native model directory.

Qwen and Whisper use CUDA on Windows. Image classifiers, translation, and speech synthesis use ONNX Runtime with DirectML. Qwen 3B stays loaded for chat. Dictation uses Whisper Large v3 Turbo for English and French and a Kinyarwanda fine-tune for Kinyarwanda.

## Development

The app uses Rust, egui, and wgpu. **ubuzima-core** handles records and persistence. **ubuzima-app** contains the shared UI and inference adapters. The platform entry points live under **apps/**.

- [Architecture](docs/architecture.md)
- [Windows test script](scripts/test_windows.ps1)
- [iOS build guide](docs/ios_build.md) for the prepared Xcode target and remaining device verification
- [Privacy and offline behavior](docs/offline_and_privacy.md)
- [Third-party notices](THIRD_PARTY_NOTICES.md)
