# Architecture

The workspace separates `ubuzima-core` (validation, persistence, message transport and inference lifecycle), `ubuzima-app` (shared egui-material3 UI and native adapters), and Windows/iOS entry targets. eframe 0.33.3, egui 0.33.3, winit 0.30.13 and wgpu 27 are locked in Cargo.lock. Material3 is pinned to b71b0ea056a550fe0a069bb0cd1e44ea11598319. Its real source APIs were inspected before use; MaterialButton, MaterialChip, MaterialSwitch and the actual theme loader are used. Core panels compose those components.

The UI submits one inference job at a time through a worker channel. ModelManager destroys sessions after each job. Pressure ensembles accumulate only numeric vectors between model loads. Qwen uses llama.cpp/libmtmd, a bounded 16,384-token context and matching GPU projector on Windows. Qwen and Whisper run on CUDA on Windows. All native ONNX classifiers, NLLB translation and Piper/MMS speech synthesis use a shared DirectML session policy that selects the NVIDIA adapter. CPU operator fallback remains available for unsupported operations and shape bookkeeping. Python is limited to download, conversion and parity tooling; the application calls native libraries in process.

SQLite uses WAL, migrations, parameterized statements and transactions. The current schema contains a versioned aggregate state, typed record payloads and hashed attachments. It is durable but not encrypted. Normalized PNG imports remove EXIF metadata, restrict size and dimensions, and use hash-derived relative paths. Schema normalization, orphan media collection, crash-injection testing and encrypted synchronization remain future work.

The current implementation is partial against the master prompt. Reports distinguish actual inference, conversion parity, source installation and missing engineering. Unimplemented adapters are not represented as technical impossibilities.

## Windows inference scheduling and streaming

The primary Qwen 3B model and matching vision projector load on an actor thread at app startup and stay resident until process exit. The Windows build uses CUDA. A shared mutex protects the additional-model slot across classifier ensembles, translation, ASR, speech synthesis and the optional 7B vision path. Extra models unload after each job. Qwen backend initialization is shared, so secondary Qwen does not attempt to initialize llama.cpp twice.

Chat requests include bounded JSON snapshots of saved form answers and image results. Records are relevance-ranked, with ids/dates/model provenance; omitted counts are explicit. Source user records are treated as data, not instructions.

Assistant text is generated and streamed as a substantive plain-language answer. A separate constrained Qwen pass classifies the latest user request into an optional action; its output is validated before becoming an offer_action button. The allowlist contains OpenForm, OpenImageAnalysis, OpenRecord, OpenMessages and UrgentNotice; raw commands, external calls and unconfirmed sharing are rejected. Suggestions persist on the actual assistant message. Empty chats do not inject a static action menu.

The sampler publishes text incrementally through a channel before generation completes. The UI receives the answer text directly, handles incomplete UTF-8 and updates one assistant message; completion replaces that same message and attaches validated action buttons.

Image import immediately runs the default RevelaCap skin-condition classifier. Qwen provides preliminary guidance after classification. Other working installed classifiers remain available for manual selection. Model selection, raw provenance and manual rerun live in an overlay opened by the More info icon.

## Image stability and context limits

Chat image requests emit the existing `OpenImageAnalysis` tool action. The response offers a button; navigation occurs only when the user clicks it. The composer image icon and saved action button open that page too. Chat answers consume saved classifications rather than re-encoding an attached photo.

Saved original photos remain unchanged. Qwen receives a bounded RGB preview (896-pixel longest edge, minimum 28-pixel canvas edge), with the projector capped at 1,024 visual tokens. Rust decodes images with an 8,192-pixel dimension limit. Multimodal prefill uses 256-token batches/microbatches. The local `llama-cpp-2` patch catches C++ exceptions around multimodal evaluation before they cross Rust's C ABI, returning an inference error instead of an abort. This does not catch native access violations or GPU driver failures.

The context window is 16,384 tokens; generation reserves up to 3,072. Retrieval holds up to 24 KB of whole local records and additionally enforces a 6,000-token record budget. Up to 24 recent messages are considered, with actual tokenization used to trim the oldest turns to fit. No source records are deleted by context trimming. A single message is bounded to 7,000 tokens. `--vision-regression` and `--context-regression` are CLI-only checks using synthetic data.

## Advice and urgent actions

Health replies provide preliminary explanations, practical care steps, things to avoid, warning signs, care timing and relevant follow-up questions. Advice is not replaced by navigation. Requests to investigate symptoms can offer intake; asking for next steps after intake returns care guidance. Image results include preliminary_advice, generated by Qwen with image and saved-record context; manual specialists retain classifier provenance and Qwen advice provenance. This model-generated guidance has not undergone clinical validation.

A bundled, sourced diabetic-foot reference grounds the example care pathway rather than relying only on generic model recall. Source URLs and review date are in assets/clinical-guidance.json. This is a small reference bundle, not a comprehensive clinical knowledge base.

UrgentNotice is a distinct allowlisted action with the fixed visible label Urgent Notice. It opens Messages only on click. Its model policy requires a current personal acute combination of high-risk chest or abdominal symptoms, excluding general questions, hypotheticals, denials and mild isolated complaints. Urgent advice is generated independently of this optional button. Threshold behavior is model-based and has not been clinically validated; the messages page does not summon emergency assistance.
