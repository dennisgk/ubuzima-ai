# Acceptance status

The application and a subset of real inference pipelines are implemented. The full master prompt is **not complete**.

Implemented and exercised: Windows Rust Material3/wgpu portrait rendering; four root routes and nested forms/chats/images/profile; SQLite WAL persistence; optional eight-section/eleven-question intake including severity zero; local demo CHW transport and confirmed form references; normalized image import; local data export; three static language catalogs; Qwen 3B/7B text and actual image inference; NLLB native generation; MMS-TTS waveform generation; rash/oral classifiers plus two diddoe CNN variants; sequential pressure-injury ensemble; original-repository download inventory; real screenshots and iOS project generation.

Incomplete engineering, distinct from access/hardware blockers:

- Whisper native ASR and Windows WASAPI recording/draft review are implemented. W2V-BERT/MMS-ASR adapters and 20 genuine reference-audio evaluations remain pending. Synthetic Kinyarwanda speech has source-model transcription errors; native output was checked against the original checkpoint.
- English/French local neural speech now uses Piper ONNX voices. Native SAPI/AVSpeechSynthesizer platform bridges remain separate unfinished work.
- Native inference/conversion for WILLIE, DiaFoot, SkinTag, the four diddoe KAN variants. Source downloads are not successful inference.
- MedGemma 1.5/4B and MedSigLIP are access-blocked by HTTP 403. The specified PayamFard repository returns HTTP 404. These are actual external blockers; no substitutes were used.
- WILLIE also has an upstream source-code blocker: its card links to the literal placeholder `<GITHUB_ORG>/<REPO>` for the required architecture definitions. The checkpoint cannot safely be treated as a plain DINOv2 classifier.
- Full model installer/import and license UI, typed streaming events, rich model lifecycle progress,  camera/crop/rotate, segmentation overlays and public-photo evaluation.
- Selected-image sharing must store a durable attachment snapshot, not only a count and form reference. Chat history and the root menu now use anchored overlays that do not reflow page content.
- Complete localized diagnostic/demo copy, professional French/Kinyarwanda review, accessibility audit, end-to-end clinical translation semantic review and output truncation handling.
- Complete iOS speech/camera/import/file-protection/native-runtime bridges, SDK compile/sign/device testing, thermal/memory verification and simulator support.
- Comprehensive UI automation and fault-injection/memory-pressure tests; current screenshots and unit/integration smoke tests cover a narrower set.

Model-specific rows and actual runtime evidence are in `reports/model_matrix.md`. Do not treat this list as a completed acceptance checklist.

Current Windows additions: resident CUDA Qwen, serialized secondary-model slot, streaming text, local saved-record context, grammar-constrained contextual action tools, automatic image routing on import/attachment, and advanced model/rerun controls in an overlay. Latest actual CLI checks are under reports; microphone hardware and GUI behavior are left for the user to test at their request.

## Image/context fix (2026-11-20)

Release build passed. Targeted CLI-only checks passed for square, 4032?3024 landscape, 3024?4032 portrait and extremely narrow synthetic images; structured automatic analysis completed without changing originals. Corrupt input returned an error and the resident model answered afterward. A real injected C++ exception was caught at the native boundary. Peak total GPU memory during vision checks was 6,049 MiB on the 8 GB RTX 4070 Laptop GPU.

The expanded-context check used 8943 input tokens and retrieved a reference code from the oldest retained message. A natural image-analysis request emitted OpenImageAnalysis. The UI routes that action to the image-analysis page; no GUI was launched or controlled for this fix. The user's exact crashing photo was not available for reproduction, so these results do not establish the precise cause of that earlier failure. No additional model adapters or mobile GPU work were performed in this change.

## Image UI and Windows GPU adapters (2026-11-20)

Image-analysis tool calls now offer a button without navigating automatically. New photos use the resident Qwen 3B classifier directly. More info uses nested menu handling and closes only on outside clicks, keeping model dropdown interaction active.

All eleven installed ONNX classifier artifacts ran through DirectML on the RTX 4070 with no CPU operator events in their inference profiles. NLLB translation, English/French Piper and Kinyarwanda MMS-TTS also completed on DirectML; their dynamic graphs retain CPU fallback for shape/indexing and unsupported auxiliary operators. No CPU fallback was disabled. See `reports/gpu_adapter_checks.json` and `reports/gpu_operator_placement.json`.

Multilingual Whisper Small (487,601,967 bytes, verified SHA256) is installed for English/French. The smaller Mbaza Kinyarwanda fine-tune returns HTTP 403 with the configured credential; the installed leophill fine-tune remains the Kinyarwanda model. Decoder text is not filtered or rewritten. Whisper CUDA build and native transcription verification passed with the primary Qwen model resident. Native logs report CUDA0 for all three transcription runs. English and a correct-accent French synthetic reference transcribed correctly apart from number formatting; the Kinyarwanda source-model error previously documented remains unchanged. No transcript filtering or rewriting was added. iOS device inference remains unimplemented/unverified as described above; these Windows results are not iOS results.

## Advice/action completion checks

The release build passed. Targeted actual Qwen tests now pass for substantive care guidance after a completed form (248 words, no navigation action), a specific intake investigation request (OpenForm), both serious acute symptom combinations (UrgentNotice), general educational questions and mild isolated symptoms (no urgent action), and structured image analysis containing preliminary_advice. See reports/advice_checks.json. These are functional behavior checks, not proof of clinical accuracy or comprehensive triage validation. All checks used CLI inference with synthetic data; the user tests the UI and microphone.

The original GPU French fixture contained question marks in place of accented characters. The correct cached reference was checked separately on CUDA and produced the expected French sentence; see reports/gpu_french_reference_check.json. The raw model output was retained.
