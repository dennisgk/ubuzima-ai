# Milestones traceability

The complete DOCX text is preserved in `milestones_source.txt`, in XML paragraph order including nested tables. Desktop Gradio/vLLM requirements are adapted to the shared native application per the master prompt. A row marked pending is not an implementation or validation pass.

| ID | Exact source requirement | Implementation / evidence | Status |
|---|---|---|---|
| DOCX-001 | Ubuzima AI | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-002 | Student Model Integration Milestones | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-003 | Core speech/language models and medical-image model servers | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-004 | Student | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-005 | Milestone 1 Core Assignment | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-006 | Keller | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-007 | Kinyarwanda ASR | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-008 | Ayush | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-009 | Multilingual Translation | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-010 | Shauryeh | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-011 | Kinyarwanda Text-to-Speech | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-012 | Each category is implemented as its own Gradio server. Where a category contains multiple models, the server must provide a model dropdown while preserving a consistent input/output contract. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-013 | 1. Program-Wide Implementation Standards | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-014 | The goal of these milestones is not model development from scratch. The goal is reproducible local inference, a clean Gradio interface, standardized outputs, and enough benchmarking information to compare models before later integration into the full Ubuzima AI pipeline. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-015 | 1.1 Required server behavior | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-016 | Every model/category runs locally on the project server; do not rely on a hosted Hugging Face inference endpoint. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-017 | Each core subsystem is one Gradio server. Each image category is one Gradio server. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-018 | If one category contains multiple models, use one dropdown to select the active model. Inputs and returned JSON must remain as consistent as possible. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-019 | Every server must show a human-readable result and a machine-readable JSON result. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-020 | Every request must report model ID and inference time. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-021 | Every server must catch invalid input and return an explicit error rather than crashing. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-022 | All servers must include a short README with environment setup, launch command, port, model repository, and known limitations. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-023 | 1.2 Common JSON envelope | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-024 | {  "task": "<server_task_name>",  "model": "<huggingface_model_id>",  "status": "ok",  "input_metadata": {},  "result": {},  "timing": {    "inference_seconds": 0.0  },  "device": "cuda:0",  "warnings": []} | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-025 | Important: classifier probabilities must be returned as numeric values between 0 and 1. If a model only returns logits, the application must apply the appropriate sigmoid conversion. | `native.rs`, `reports/native_smoke.json` | partial: two classifiers tested, others tracked separately |
| DOCX-026 | 2. Milestone 1 - Core Speech and Language Models | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-027 | Milestone 1 is the primary milestone. Each student owns one core subsystem from model loading through a working Gradio server and a small reproducible evaluation set. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-028 | Student | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-029 | Subsystem | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-030 | Models | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-031 | Primary output | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-032 | Keller | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-033 | ASR | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-034 | Badrex W2V-BERT; Leophill Whisper; Meta MMS | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-035 | Kinyarwanda transcript + comparison metrics | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-036 | Ayush | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-037 | Translation | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-038 | NLLB-200 distilled 600M | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-039 | RW/EN/FR translated text | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-040 | Shauryeh | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-041 | TTS | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-042 | MMS-TTS-KIN | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-043 | Kinyarwanda waveform + WAV file | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-044 | 3. Keller - Milestone 1: Kinyarwanda ASR Server | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-045 | Build one Gradio ASR server that supports three Kinyarwanda speech-recognition backends and allows the same recording to be processed by any one model. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-046 | Models | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-047 | badrex/w2v-bert-2.0-kinyarwanda-asr; leophill/whisper-large-v3-turbo-sw-kinyarwanda; facebook/mms-1b-all | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-048 | Required audio | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-049 | Single-channel speech; normalize to mono float32. CTC/MMS paths must use 16 kHz audio. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-050 | Primary result | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-051 | Kinyarwanda transcript with per-model latency. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-052 | 3.1 Model-specific implementation | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-053 | A. Badrex W2V-BERT 2.0 Kinyarwanda ASR | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-054 | Hugging Face | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-055 | badrex/w2v-bert-2.0-kinyarwanda-asr | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-056 | Native model input | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-057 | Audio waveform. Convert uploaded/recorded audio to mono 16 kHz float32 before processor/tokenizer inference. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-058 | Native model output | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-059 | Frame-level vocabulary logits. Greedy CTC decoding converts argmax token IDs to the final transcript. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-060 | Required Gradio Inputs | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-061 | Audio upload | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-062 | Microphone recording | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-063 | Optional reference transcript  | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-064 | Required Gradio Outputs | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-065 | Transcript | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-066 | Audio duration | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-067 | Inference time | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-068 | Real-time factor | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-069 | Optional WER breakdown | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-070 | Required JSON Output | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-071 | {  "task": "asr",  "model": "badrex/w2v-bert-2.0-kinyarwanda-asr",  "input_metadata": {    "sample_rate_hz": 16000,    "duration_seconds": 0.0  },  "result": {    "transcript": "string"  },  "evaluation": {    "reference_transcript": "string or null",    "wer": "number or null",    "substitutions": "integer or null",    "deletions": "integer or null",    "insertions": "integer or null"  },  "timing": {    "inference_seconds": 0.0,    "real_time_factor": 0.0  }} | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-072 | WER and Reference Testing | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-073 | This is basically testing meant to ensure that the model is actually converting speech into the expected words. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-074 | WER is word error rate. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-075 | You must use actual Kinyarwanda audio and a supplied transcript to calculate this. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-076 | Make sure to keep track of where you download Kinyarwanda audio and transcripts from for validating WER. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-077 | Acceptance Criteria | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-078 | A saved test recording produces a transcript without network inference. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-079 | Audio resampling is performed automatically when source audio is not 16 kHz. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-080 | Reference-text mode returns WER plus S/D/I counts. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-081 | B. Leophill Whisper Large-v3 Turbo Kinyarwanda | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-082 | Hugging Face | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-083 | leophill/whisper-large-v3-turbo-sw-kinyarwanda | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-084 | Native model input | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-085 | Audio waveform processed through the Whisper processor into log-Mel features. Use the repository's intended language/task configuration. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-086 | Native model output | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-087 | Generated token sequence decoded into a transcript; optional timestamp information may be exposed if the selected inference path supports it. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-088 | Required Gradio Inputs | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-089 | Audio upload | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-090 | Microphone recording | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-091 | Optional reference transcript | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-092 | Required Gradio Outputs | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-093 | Transcript | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-094 | Inference time | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-095 | Real-time factor | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-096 | Optional segment/timestamp list | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-097 | Optional WER breakdown | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-098 | Required JSON Contract | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-099 | {  "task": "asr",  "model": "leophill/whisper-large-v3-turbo-sw-kinyarwanda",  "result": {    "transcript": "string",    "segments": [      {        "start_seconds": 0.0,        "end_seconds": 0.0,        "text": "string"      }    ]  },  "evaluation": {    "wer": "number or null"  },  "timing": {    "inference_seconds": 0.0,    "real_time_factor": 0.0  }} | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-100 | Acceptance Criteria | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-101 | Transcript is generated using the fine-tuned checkpoint, not base Whisper. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-102 | If timestamps are not reliable in the chosen path, return an empty segments array rather than inventing timestamps. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-103 | C. Meta MMS-1B-all - Kinyarwanda Adapter | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-104 | Hugging Face | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-105 | facebook/mms-1b-all | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-106 | Native model input | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-107 | Mono 16 kHz audio waveform. Explicitly load/switch to the Kinyarwanda adapter using language code kin. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-108 | Native model output | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-109 | Frame-level CTC logits decoded to Kinyarwanda text. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-110 | Required Gradio Inputs | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-111 | Audio upload | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-112 | Microphone recording | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-113 | Optional reference transcript | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-114 | Required Gradio Outputs | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-115 | Transcript | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-116 | Loaded adapter name | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-117 | Inference time | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-118 | Real-time factor | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-119 | Optional WER breakdown | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-120 | Required JSON Contract | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-121 | {  "task": "asr",  "model": "facebook/mms-1b-all",  "result": {    "language_adapter": "kin",    "transcript": "string"  },  "evaluation": {    "wer": "number or null"  },  "timing": {    "inference_seconds": 0.0,    "real_time_factor": 0.0  }} | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-122 | Acceptance Criteria | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-123 | Server logs and JSON must confirm that the kin adapter was loaded. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-124 | The same normalized audio must be usable across all three ASR backends. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-125 | 3.2 Combined ASR Gradio behavior | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-126 | Model dropdown: Badrex / Leophill Whisper / Meta MMS / Run all three. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-127 | When Run all three is selected, return a results array containing one complete result object per model. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-128 | Add an optional reference transcript box. If populated, compute WER independently for every selected model. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-129 | Include a CSV export button for benchmark runs with columns: file_name, model, transcript, WER, substitutions, deletions, insertions, inference_seconds, RTF. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-130 | 3.3 Milestone 1 completion criteria | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-131 | All three models load and infer locally on the server GPU. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-132 | One uploaded audio clip can be run through all three models without re-uploading. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-133 | At least 20 Kinyarwanda test recordings are stored with reference transcripts for repeatable comparison. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-134 | The server does not crash on stereo audio, non-16-kHz audio, empty audio, or an unsupported file type. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-135 | 4. Ayush - Milestone 1: Translation Server | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-136 | Build one Gradio translation server around NLLB-200 distilled 600M for Kinyarwanda, English, and French. The server must support all six directed language pairs and return exact source/target metadata. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-137 | Model | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-138 | facebook/nllb-200-distilled-600M | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-139 | Languages | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-140 | Kinyarwanda = kin_Latn; English = eng_Latn; French = fra_Latn. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-141 | Primary result | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-142 | Translated text plus token counts, language codes, and inference timing. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-143 | 4.1 Required Gradio inputs | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-144 | Source text box. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-145 | Source language dropdown: Kinyarwanda / English / French. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-146 | Target language dropdown: Kinyarwanda / English / French. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-147 | Optional 'Back translate' checkbox for evaluation only. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-148 | 4.2 Required outputs | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-149 | Translated text. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-150 | Exact NLLB source and target codes used. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-151 | Input character count and token count. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-152 | Output token count. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-153 | Inference time. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-154 | If back-translation is enabled: the back-translated string in a separate field; do not overwrite the primary translation. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-155 | 4.3 Required JSON contract | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-156 | {  "task": "translation",  "model": "facebook/nllb-200-distilled-600M",  "input_metadata": {    "source_language": "Kinyarwanda",    "source_code": "kin_Latn",    "target_language": "English",    "target_code": "eng_Latn",    "input_characters": 0,    "input_tokens": 0  },  "result": {    "translated_text": "string",    "output_tokens": 0,    "back_translation": "string or null"  },  "timing": {    "inference_seconds": 0.0  }} | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-157 | 4.4 Required test set | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-158 | At least 30 fixed phrases total. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-159 | Include symptoms, body parts, negations, quantities/numbers, symptom duration, referral instructions, pain descriptions, and urgent phrases. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-160 | At least five phrases must specifically test negation (for example, 'no fever' vs 'fever'). | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-161 | At least five phrases must contain numbers, dates, temperatures, or durations. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-162 | 4.5 Milestone 1 completion criteria | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-163 | All six translation directions work in one server. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-164 | Invalid source=target selections are rejected before inference. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-165 | Long text is handled explicitly: either chunked with documented behavior or rejected with a clear maximum-length message. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-166 | A CSV export records source text, translated text, source code, target code, token counts, and inference time. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-167 | 5. Shauryeh - Milestone 1: Kinyarwanda Text-to-Speech Server | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-168 | Build one Gradio TTS server using Meta MMS-TTS-KIN. The server converts Kinyarwanda text into a playable waveform and a saved WAV file while returning reproducibility and timing metadata. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-169 | Model | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-170 | facebook/mms-tts-kin | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-171 | Native input | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-172 | Kinyarwanda text tokenized with the checkpoint tokenizer. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-173 | Native output | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-174 | Generated waveform tensor; model sampling rate = 16,000 Hz. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-175 | 5.1 Required Gradio inputs | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-176 | Kinyarwanda text box. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-177 | Example-phrase dropdown populated with phrases. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-178 | Optional random seed field; the VITS duration predictor is stochastic, so a seed is required for repeatable audio. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-179 | 5.2 Required outputs | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-180 | Playable audio widget. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-181 | Downloadable WAV file. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-182 | Sampling rate. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-183 | Generated duration in seconds. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-184 | Inference time and real-time factor. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-185 | Seed used. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-186 | 5.3 Required JSON contract | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-187 | {  "task": "tts",  "model": "facebook/mms-tts-kin",  "input_metadata": {    "text": "string",    "characters": 0,    "seed": 1234  },  "result": {    "audio_file": "path/to/output.wav",    "sample_rate_hz": 16000,    "duration_seconds": 0.0  },  "timing": {    "inference_seconds": 0.0,    "real_time_factor": 0.0  }} | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-188 | 5.4 Required phrase library | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-189 | Greeting/intake prompt. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-190 | Symptom question. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-191 | Follow-up question. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-192 | Routine referral statement. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-193 | Urgent referral statement. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-194 | Project disclaimer. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-195 | 5.5 Milestone 1 completion criteria | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-196 | Arbitrary Kinyarwanda text generates playable audio locally. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-197 | The WAV is written at the model's native 16 kHz sampling rate. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-198 | The same text + seed can be regenerated reproducibly as closely as the model permits. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-199 | A batch mode can generate the entire standard phrase library and save all WAV files. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-200 | 6. Milestone 2 - Medical Image Category Servers | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-201 | Each student builds four additional Gradio servers. Each server corresponds to one image-analysis category. If multiple models belong to the category, the server must expose a model dropdown rather than creating separate servers. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-202 | Student | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-203 | Category | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-204 | Model(s) | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-205 | Keller | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-206 | General Medical Photo Analysis | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-207 | google/medgemma-1.5-4b-it; google/medgemma-4b-it | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-208 | Keller | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-209 | General Medical Zero-Shot Classification | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-210 | google/medsiglip-448 | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-211 | Keller | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-212 | General Wound Analysis | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-213 | QianGroup/willie-weights | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-214 | Keller | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-215 | General Vision Baseline | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-216 | Qwen/Qwen2.5-VL-3B-Instruct; Qwen/Qwen2.5-VL-7B-Instruct behind vLLM | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-217 | Ayush | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-218 | Rash / Inflammatory Skin | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-219 | RevelaCap/clinical-skin-condition-v1 | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-220 | Ayush | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-221 | Infectious / Parasitic Skin | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-222 | Radubotchway/dermaid-skin-condition-classifier | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-223 | Ayush | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-224 | Skin Lesion Taxonomy | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-225 | skintaglabs/siglip-skin-lesion-classifier | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-226 | Ayush | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-227 | Broader 14-Class Skin Taxonomy | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-228 | diddoe/skin-lesion-classifiers | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-229 | Shauryeh | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-230 | Wound Type | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-231 | PayamFard123/dermaintel-wound-classifier | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-232 | Shauryeh | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-233 | Diabetic Foot | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-234 | RuthvikBandari/DiaFoot.AI | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-235 | Shauryeh | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-236 | Pressure Injury | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-237 | MrCzaro/Pressure_sore_classifier_YOLO | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-238 | Shauryeh | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-239 | Oral / Mouth | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-240 | nsr51324/Oral_Diseases_Image_Classification | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-241 | Standard image-server rule: return the model's native/derived quantitative output in JSON and show the same information visually in Gradio. Do not replace classifier scores with an LLM-generated narrative. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-242 | 7. Keller - Milestone 2 Image Servers | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-243 | 7.1 General Medical Photo Analysis | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-244 | Hugging Face | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-245 | google/medgemma-1.5-4b-it; google/medgemma-4b-it | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-246 | Model type | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-247 | Medical vision-language model (multimodal generative transformer). | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-248 | Native model input | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-249 | One medical photograph + text prompt. MedGemma 1.5 normalizes images to 896 x 896 internally. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-250 | Native model output | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-251 | Generated text tokens. The server must prompt the model to return structured JSON and separately preserve the raw generated text. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-252 | Required Gradio Inputs | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-253 | Image upload | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-254 | Model dropdown | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-255 | Editable analysis prompt | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-256 | JSON-only mode checkbox | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-257 | Required Gradio Outputs | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-258 | Raw generated response | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-259 | Validated/parsed JSON | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-260 | Parse status | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-261 | Inference time | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-262 | Required JSON Contract | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-263 | {  "task": "general_medical_photo_analysis",  "model": "google/medgemma-1.5-4b-it",  "result": {    "body_region": "string or null",    "image_quality": {      "usable": true,      "issues": [        "string"      ]    },    "primary_visual_category": "wound\|rash\|lesion\|swelling\|discoloration\|oral\|other\|normal\|uncertain",    "visible_findings": [      {        "finding": "string",        "location": "string or null",        "description": "string"      }    ],    "uncertainties": [      "string"    ]  },  "raw_generation": "string",  "json_parse_success": true} | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-264 | Acceptance Criteria | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-265 | The default system prompt explicitly requests the schema above. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-266 | If generated JSON is invalid, return raw_generation and json_parse_success=false; do not fabricate missing fields. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-267 | Both MedGemma checkpoints must use the same Gradio inputs and JSON structure. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-268 | 7.2 General Medical Zero-Shot Classification | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-269 | Hugging Face | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-270 | google/medsiglip-448 | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-271 | Model type | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-272 | Medical image-text dual encoder / contrastive embedding model. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-273 | Native model input | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-274 | One image plus a user-supplied list of candidate text labels. Image is processed at the checkpoint's 448-pixel resolution. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-275 | Native model output | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-276 | Image embedding + text embeddings; similarity/logit scores between the image and each candidate label. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-277 | Required Gradio Inputs | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-278 | Image upload | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-279 | Multiline candidate-label box | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-280 | Preset label set dropdown | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-281 | Required Gradio Outputs | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-282 | Ranked labels | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-283 | Raw similarity/logit score per label | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-284 | Optional application-side softmax-normalized score | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-285 | Top label | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-286 | Inference time | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-287 | Required JSON Contract | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-288 | {  "task": "medical_zero_shot_classification",  "model": "google/medsiglip-448",  "result": {    "ranked_labels": [      {        "label": "string",        "similarity_score": 0.0,        "normalized_score": 0.0      }    ],    "top_label": "string"  },  "warnings": [    "normalized_score is application-derived and is not a calibrated clinical probability"  ]} | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-289 | Acceptance Criteria | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-290 | Candidate labels are never hard-coded as the only allowed labels. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-291 | The UI displays both raw similarity and normalized ranking. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-292 | The JSON warning must make clear that normalized scores are not calibrated disease probabilities. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-293 | 7.3 General Wound Analysis | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-294 | Hugging Face | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-295 | QianGroup/willie-weights | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-296 | Model type | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-297 | Unified wound computer-vision framework: image classification + wound segmentation + segmentation-derived localization. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-298 | Native model input | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-299 | Clinical wound photograph. Model-size dropdown: Mini / Base / XL. Use the repository's matching classification and segmentation checkpoints. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-300 | Native model output | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-301 | Five-class wound classification plus binary wound mask. Localization is derived from the predicted mask. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-302 | Required Gradio Inputs | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-303 | Wound photograph | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-304 | WILLIE size dropdown: Mini/Base/XL | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-305 | Segmentation decoder option if applicable | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-306 | Required Gradio Outputs | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-307 | Top wound class | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-308 | All five class scores | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-309 | Mask overlay | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-310 | Downloadable mask | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-311 | Bounding box derived from mask | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-312 | Pixel/relative wound area | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-313 | Inference time | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-314 | Required JSON Contract | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-315 | {  "task": "general_wound_analysis",  "model": "QianGroup/willie-weights",  "result": {    "classification": {      "top_class": "diabetic\|pressure\|surgical\|venous\|no_wound",      "scores": {        "diabetic": 0.0,        "pressure": 0.0,        "surgical": 0.0,        "venous": 0.0,        "no_wound": 0.0      }    },    "segmentation": {      "mask_file": "path/to/mask.png",      "wound_pixels": 0,      "relative_area": 0.0    },    "localization": {      "bbox_xyxy": [        0,        0,        0,        0      ]    }  }} | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-316 | Acceptance Criteria | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-317 | Classification, segmentation, and localization all run from the same uploaded image. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-318 | Bounding box must be computed from the segmentation output rather than guessed. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-319 | Mini/Base/XL use the same JSON schema. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-320 | 7.4 General Vision Baseline via vLLM | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-321 | Hugging Face | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-322 | Qwen/Qwen2.5-VL-3B-Instruct; Qwen/Qwen2.5-VL-7B-Instruct | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-323 | Model type | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-324 | General-purpose multimodal vision-language model served behind vLLM. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-325 | Native model input | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-326 | One image + free-text prompt sent through the vLLM endpoint using the selected 3B or 7B model. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-327 | Native model output | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-328 | Generated text completion. Server must request the same structured observation schema used for MedGemma so the two VLMs can be compared. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-329 | Required Gradio Inputs | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-330 | Image upload | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-331 | Model dropdown: 3B/7B | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-332 | Prompt box | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-333 | vLLM endpoint configuration | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-334 | Required Gradio Outputs | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-335 | Raw response | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-336 | Parsed JSON | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-337 | Parse status | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-338 | Selected model | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-339 | Inference time | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-340 | Required JSON Contract | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-341 | {  "task": "general_vision_baseline",  "model": "Qwen/Qwen2.5-VL-7B-Instruct",  "result": {    "body_region": "string or null",    "image_quality": {      "usable": true,      "issues": [        "string"      ]    },    "primary_visual_category": "string",    "visible_findings": [      {        "finding": "string",        "location": "string or null",        "description": "string"      }    ],    "uncertainties": [      "string"    ]  },  "raw_generation": "string",  "json_parse_success": true} | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-342 | Acceptance Criteria | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-343 | 3B and 7B models are accessed through one Gradio server. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-344 | Use the same structured output prompt as MedGemma whenever possible. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-345 | If vLLM structured output / JSON schema enforcement is available in the deployed version, use it. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-346 | 8. Ayush - Milestone 2 Image Servers | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-347 | 8.1 Rash / Inflammatory Skin | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-348 | Hugging Face | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-349 | RevelaCap/clinical-skin-condition-v1 | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-350 | Model type | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-351 | EfficientNet-B0 image classifier with a five-class head. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-352 | Native model input | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-353 | Clinical/macroscopic RGB skin photograph. Resize to 224 x 224; ImageNet normalization. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-354 | Native model output | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-355 | Five logits converted with softmax to five class probabilities. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-356 | Required Gradio Inputs | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-357 | Clinical skin photograph | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-358 | Required Gradio Outputs | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-359 | Top class | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-360 | All five probabilities | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-361 | Confidence bar chart | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-362 | Inference time | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-363 | Required JSON Contract | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-364 | {  "task": "rash_inflammatory_skin",  "model": "RevelaCap/clinical-skin-condition-v1",  "result": {    "top_class": "string",    "scores": {      "eczema_dermatitis": 0.0,      "urticaria_allergic_reaction": 0.0,      "folliculitis_acne_like": 0.0,      "psoriasis_papulosquamous": 0.0,      "lesion_dermoscopic_review_recommended": 0.0    }  }} | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-365 | Acceptance Criteria | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-366 | Reject or warn on non-RGB input after conversion. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-367 | Do not label the lesion-routing class as cancer; preserve the repository wording. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-368 | 8.2 Infectious / Parasitic Skin | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-369 | Hugging Face | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-370 | Radubotchway/dermaid-skin-condition-classifier | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-371 | Model type | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-372 | MobileNetV2 transfer-learning classifier with 9-way softmax output. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-373 | Native model input | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-374 | RGB skin photograph resized to 128 x 128 and rescaled to [0,1]. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-375 | Native model output | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-376 | Nine softmax probabilities in class_names.txt order. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-377 | Required Gradio Inputs | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-378 | Skin-condition photograph | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-379 | Required Gradio Outputs | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-380 | Top class | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-381 | All nine class probabilities | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-382 | Inference time | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-383 | Required JSON Contract | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-384 | {  "task": "infectious_parasitic_skin",  "model": "Radubotchway/dermaid-skin-condition-classifier",  "result": {    "top_class": "string",    "scores": {      "cellulitis": 0.0,      "impetigo": 0.0,      "clear_skin": 0.0,      "athletes_foot": 0.0,      "nail_fungus": 0.0,      "ringworm": 0.0,      "cutaneous_larva_migrans": 0.0,      "chicken_pox": 0.0,      "shingles": 0.0    }  }} | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-385 | Acceptance Criteria | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-386 | Class order must be loaded from the repository class_names.txt, not manually assumed in code. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-387 | Display a warning that the model was trained on a small research dataset. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-388 | 8.3 Skin Lesion Taxonomy | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-389 | Hugging Face | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-390 | skintaglabs/siglip-skin-lesion-classifier | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-391 | Model type | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-392 | Fine-tuned SigLIP vision transformer with lesion condition and optional binary triage classifier artifacts. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-393 | Native model input | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-394 | Skin-lesion image processed with the SigLIP 384-pixel image processor. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-395 | Native model output | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-396 | 10-class condition scores; repository also supplies separate binary benign/malignant classifier artifacts. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-397 | Required Gradio Inputs | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-398 | Skin-lesion photograph | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-399 | Output mode dropdown: 10-class taxonomy / binary triage / both | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-400 | Required Gradio Outputs | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-401 | 10-class ranking | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-402 | Optional benign/malignant probabilities | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-403 | Top condition | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-404 | Inference time | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-405 | Required JSON Contract | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-406 | {  "task": "skin_lesion_taxonomy",  "model": "skintaglabs/siglip-skin-lesion-classifier",  "result": {    "condition_estimation": {      "top_class": "string",      "scores": {        "melanoma": 0.0,        "bcc": 0.0,        "scc": 0.0,        "actinic_keratosis": 0.0,        "melanocytic_nevus": 0.0,        "seborrheic_keratosis": 0.0,        "dermatofibroma": 0.0,        "vascular_lesion": 0.0,        "non_neoplastic": 0.0,        "other_unknown": 0.0      }    },    "binary_triage": {      "benign_probability": "number or null",      "malignant_probability": "number or null",      "classifier_artifact": "string or null"    }  }} | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-407 | Acceptance Criteria | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-408 | Condition estimation and binary triage are treated as distinct outputs. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-409 | If the binary classifier is not loaded, return nulls rather than deriving benign/malignant from the 10-class scores. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-410 | 8.4 Broader 14-Class Skin Taxonomy | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-411 | Hugging Face | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-412 | diddoe/skin-lesion-classifiers | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-413 | Model type | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-414 | Six alternative PyTorch image classifiers: two custom CNNs and four KAN-ViT hybrid architectures. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-415 | Native model input | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-416 | Skin image; preprocessing must match the selected architecture from the accompanying project code. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-417 | Native model output | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-418 | 14 logits converted to 14 class probabilities. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-419 | Required Gradio Inputs | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-420 | Skin image | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-421 | Model dropdown for the six checkpoints | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-422 | Required Gradio Outputs | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-423 | Top class | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-424 | All 14 probabilities | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-425 | Selected architecture | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-426 | Inference time | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-427 | Required JSON Contract | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-428 | {  "task": "broad_skin_taxonomy_14_class",  "model": "diddoe/skin-lesion-classifiers",  "result": {    "selected_checkpoint": "string",    "top_class": "string",    "scores": [      {        "class_index": 0,        "label": "string",        "probability": 0.0      }    ]  }} | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-429 | Acceptance Criteria | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-430 | Load the 14 label names from the associated repository/dataset mapping and include them in JSON; do not invent labels from memory. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-431 | All six checkpoints must return the same scores array structure. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-432 | At minimum, implement the repository's best-performing documented checkpoint plus one alternate checkpoint for comparison. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-433 | 9. Shauryeh - Milestone 2 Image Servers | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-434 | 9.1 Wound Type | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-435 | Hugging Face | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-436 | PayamFard123/dermaintel-wound-classifier | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-437 | Model type | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-438 | ViT-Base image classifier fine-tuned for seven wound categories. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-439 | Native model input | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-440 | RGB wound image processed to the checkpoint's 224 x 224 input through ViTImageProcessor. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-441 | Native model output | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-442 | Seven class logits converted to softmax probabilities. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-443 | Required Gradio Inputs | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-444 | Wound photograph | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-445 | Required Gradio Outputs | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-446 | Top wound type | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-447 | All seven probabilities | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-448 | Inference time | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-449 | Required JSON Contract | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-450 | {  "task": "wound_type",  "model": "PayamFard123/dermaintel-wound-classifier",  "result": {    "top_class": "string",    "scores": {      "pressure_ulcer_injury": 0.0,      "venous_ulcer": 0.0,      "arterial_ulcer": 0.0,      "diabetic_ulcer": 0.0,      "surgical_wound": 0.0,      "traumatic_wound": 0.0,      "normal_healthy_skin": 0.0    }  }} | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-451 | Acceptance Criteria | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-452 | Use the model's config/id2label mapping when available and verify it against the published seven-class order. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-453 | Show all seven scores, not only the argmax class. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-454 | 9.2 Diabetic Foot | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-455 | Hugging Face | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-456 | RuthvikBandari/DiaFoot.AI | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-457 | Model type | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-458 | Cascaded multi-task model: DINOv2-based 3-class triage classifier + DINOv2/UPerNet wound segmenter. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-459 | Native model input | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-460 | Foot photograph. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-461 | Native model output | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-462 | Stage 1: Healthy / Non-DFU / DFU classification. Stage 2: binary wound segmentation when a wound is present. Repository pipeline also measures wound area in mm² when its scale assumptions are satisfied. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-463 | Required Gradio Inputs | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-464 | Foot photograph | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-465 | Required Gradio Outputs | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-466 | Three triage probabilities | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-467 | Top triage class | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-468 | Wound mask overlay | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-469 | Mask download | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-470 | Wound area output when valid | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-471 | Inference time | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-472 | Required JSON Contract | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-473 | {  "task": "diabetic_foot",  "model": "RuthvikBandari/DiaFoot.AI",  "result": {    "triage": {      "top_class": "healthy\|non_dfu\|dfu",      "scores": {        "healthy": 0.0,        "non_dfu": 0.0,        "dfu": 0.0      }    },    "segmentation": {      "mask_file": "path/to/mask.png or null",      "wound_pixels": "integer or null",      "relative_area": "number or null",      "area_mm2": "number or null"    }  }} | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-474 | Acceptance Criteria | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-475 | Do not report area_mm2 unless the repository's required calibration/scale assumptions are actually met. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-476 | If classification indicates no wound, segmentation may be skipped and mask fields returned as null. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-477 | 9.3 Pressure Injury | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-478 | Hugging Face | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-479 | MrCzaro/Pressure_sore_classifier_YOLO | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-480 | Model type | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-481 | Two-stage ensemble of Ultralytics YOLO image-classification models. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-482 | Native model input | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-483 | Clinical pressure-sore photograph. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-484 | Native model output | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-485 | Stage 1 averages three binary-model softmax outputs for Pressure Sore vs No Pressure Sore. If positive, Stage 2 averages three multiclass models for Stage I / II / III / IV. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-486 | Required Gradio Inputs | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-487 | Clinical pressure-sore photograph | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-488 | Required Gradio Outputs | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-489 | Binary ensemble probabilities | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-490 | Pressure-sore present/absent result | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-491 | If present: four staging probabilities and top stage | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-492 | Per-model probabilities in an expandable debug table | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-493 | Inference time | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-494 | Required JSON Contract | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-495 | {  "task": "pressure_injury",  "model": "MrCzaro/Pressure_sore_classifier_YOLO",  "result": {    "stage1": {      "pressure_sore_probability": 0.0,      "no_pressure_sore_probability": 0.0,      "detected": true    },    "stage2": {      "executed": true,      "top_stage": "I\|II\|III\|IV\|null",      "scores": {        "stage_I": 0.0,        "stage_II": 0.0,        "stage_III": 0.0,        "stage_IV": 0.0      }    }  }} | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-496 | Acceptance Criteria | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-497 | Implement the published 3-model average for Stage 1 and 3-model average for Stage 2. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-498 | Stage 2 must not run when Stage 1 returns No Pressure Sore. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-499 | Do not collapse the two stages into one fake five-class probability distribution. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-500 | 9.4 Oral / Mouth | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-501 | Hugging Face | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-502 | nsr51324/Oral_Diseases_Image_Classification | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-503 | Model type | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-504 | ImageNet-pretrained ResNet50 fine-tuned as a six-class intraoral image classifier. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-505 | Native model input | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-506 | Single intraoral photograph preprocessed with the repository's ResNet50 inference transform. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-507 | Native model output | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-508 | Six class logits converted to probabilities. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-509 | Required Gradio Inputs | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-510 | Intraoral photograph | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-511 | Required Gradio Outputs | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-512 | Top oral condition | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-513 | All six class probabilities | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-514 | Inference time | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-515 | Required JSON Contract | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-516 | {  "task": "oral_mouth",  "model": "nsr51324/Oral_Diseases_Image_Classification",  "result": {    "top_class": "string",    "scores": {      "calculus": 0.0,      "caries": 0.0,      "gingivitis": 0.0,      "ulcers": 0.0,      "tooth_discoloration": 0.0,      "hypodontia": 0.0    }  }} | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-517 | Acceptance Criteria | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-518 | Verify class-index order against the repository before hard-coding JSON keys. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-519 | Return the complete six-class score distribution. | `native.rs`, `reports/native_smoke.json` | partial: two classifiers tested, others tracked separately |
| DOCX-520 | 10. Final Deliverables for Each Milestone | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-521 | 10.1 Milestone 1 submission package | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-522 | Source code for the Gradio server. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-523 | requirements.txt with pinned major package versions. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-524 | README with exact launch command and expected port. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-525 | At least 3 screenshots of the running interface. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-526 | Saved benchmark/test inputs and outputs. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-527 | JSON example for every model path in the server. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-528 | Short notes on model-loading problems, GPU memory use, and any unresolved issues. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-529 | 10.2 Milestone 2 submission package | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-530 | Four independent category servers per student. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-531 | At least five test images per category using public/non-sensitive examples. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-532 | One saved JSON result per test image. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-533 | For classifiers: full class-score distribution, not just top-1 label. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-534 | For segmenters: saved mask plus quantitative mask metadata. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-535 | For generative VLMs: raw text plus parsed JSON and parse-success flag. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-536 | 10.3 Definition of 'working' | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-537 | A server is considered working only when I am able to start it from the README, open the Gradio page, submit a valid input, obtain the expected human-readable output and JSON output, and reproduce the result path without editing the source code. Do not worry too much about ‘working’ for now as we will work through any server difficulties.  | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-538 | 10.4 Later integration target | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-539 | These servers are intentionally independent in this phase. Later, the ASR, translation, TTS, medical-image category servers, and Qwen vLLM endpoint can be connected behind a single application orchestrator. The standardized JSON contracts in this document are intended to make that integration straightforward. | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-540 | Appendix A - Hugging Face Model Repositories | `crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports | pending / review |
| DOCX-541 | https://huggingface.co/badrex/w2v-bert-2.0-kinyarwanda-asr | `model-manifests/models.json`, `reports/download.log` | registered and access attempted |
| DOCX-542 | https://huggingface.co/leophill/whisper-large-v3-turbo-sw-kinyarwanda | `model-manifests/models.json`, `reports/download.log` | registered and access attempted |
| DOCX-543 | https://huggingface.co/facebook/mms-1b-all | `model-manifests/models.json`, `reports/download.log` | registered and access attempted |
| DOCX-544 | https://huggingface.co/facebook/nllb-200-distilled-600M | `model-manifests/models.json`, `reports/download.log` | registered and access attempted |
| DOCX-545 | https://huggingface.co/facebook/mms-tts-kin | `model-manifests/models.json`, `reports/download.log` | registered and access attempted |
| DOCX-546 | https://huggingface.co/google/medgemma-1.5-4b-it | `model-manifests/models.json`, `reports/download.log` | registered and access attempted |
| DOCX-547 | https://huggingface.co/google/medgemma-4b-it | `model-manifests/models.json`, `reports/download.log` | registered and access attempted |
| DOCX-548 | https://huggingface.co/google/medsiglip-448 | `model-manifests/models.json`, `reports/download.log` | registered and access attempted |
| DOCX-549 | https://huggingface.co/QianGroup/willie-weights | `model-manifests/models.json`, `reports/download.log` | registered and access attempted |
| DOCX-550 | https://huggingface.co/Qwen/Qwen2.5-VL-3B-Instruct | `model-manifests/models.json`, `reports/download.log` | registered and access attempted |
| DOCX-551 | https://huggingface.co/Qwen/Qwen2.5-VL-7B-Instruct | `model-manifests/models.json`, `reports/download.log` | registered and access attempted |
| DOCX-552 | https://huggingface.co/RevelaCap/clinical-skin-condition-v1 | `model-manifests/models.json`, `reports/download.log` | registered and access attempted |
| DOCX-553 | https://huggingface.co/Radubotchway/dermaid-skin-condition-classifier | `model-manifests/models.json`, `reports/download.log` | registered and access attempted |
| DOCX-554 | https://huggingface.co/skintaglabs/siglip-skin-lesion-classifier | `model-manifests/models.json`, `reports/download.log` | registered and access attempted |
| DOCX-555 | https://huggingface.co/diddoe/skin-lesion-classifiers | `model-manifests/models.json`, `reports/download.log` | registered and access attempted |
| DOCX-556 | https://huggingface.co/PayamFard123/dermaintel-wound-classifier | `model-manifests/models.json`, `reports/download.log` | registered and access attempted |
| DOCX-557 | https://huggingface.co/RuthvikBandari/DiaFoot.AI | `model-manifests/models.json`, `reports/download.log` | registered and access attempted |
| DOCX-558 | https://huggingface.co/MrCzaro/Pressure_sore_classifier_YOLO | `model-manifests/models.json`, `reports/download.log` | registered and access attempted |
| DOCX-559 | https://huggingface.co/nsr51324/Oral_Diseases_Image_Classification | `model-manifests/models.json`, `reports/download.log` | registered and access attempted |