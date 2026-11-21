# iOS verification checklist

All items below are pending; Windows cannot verify them.

- Build/link Rust static library against the actual iOS SDK and generate the Xcode project.
- Select user-owned signing team, bundle identifier and physical iPhone 16.
- First launch, full-screen Metal surface, portrait sizing, Dynamic Island and home indicator.
- Check actual safe-area handling against winit/egui insets, avoid applying padding twice.
- Keyboard focus, compositor resize, composer avoidance and dismiss behavior.
- Storage durability across termination/relaunch and iOS protected file classes/backup exclusion.
- Implement and verify app-private model installer with hash verification and document-picker import.
- Link and validate native ONNX / Core ML provider fallback and Metal llama.cpp.
- Run text and image inference, verify projector pairing, measure peak RAM, thermal load and cancellation.
- Implement microphone/audio-session interruptions, camera/gallery, permission refusal/retry and foreground/background lifecycle.
- Require on-device English/French speech support, never permit silent cloud fallback.
- Implement Kinyarwanda ASR/TTS, dynamic translation and edit-before-send voice drafts.
- Human review of French/Kinyarwanda copy, accessibility and touch targets.
- Model license restrictions, secret scan and IPA contents inspection.
