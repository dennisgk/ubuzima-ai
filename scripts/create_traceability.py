from pathlib import Path
import json
r=Path(__file__).resolve().parents[1]
lines=['# Milestones traceability','', 'The complete DOCX text is preserved in `milestones_source.txt`, in XML paragraph order including nested tables. Desktop Gradio/vLLM requirements are adapted to the shared native application per the master prompt. A row marked pending is not an implementation or validation pass.','', '| ID | Exact source requirement | Implementation / evidence | Status |','|---|---|---|---|']
for i,t in enumerate((r/'docs/milestones_source.txt').read_text(encoding='utf8').splitlines(),1):
 if not t.strip():continue
 text=t.replace('|','\\|')
 location='`crates/ubuzima-app`, `ubuzima-core`; native contracts pending unless covered by reports'
 status='pending / review'
 if t.startswith('https://huggingface.co/'):
  location='`model-manifests/models.json`, `reports/download.log`';status='registered and access attempted'
 if 'classifier probabilities' in t.lower() or 'six-class score' in t.lower():
  location='`native.rs`, `reports/native_smoke.json`';status='partial: two classifiers tested, others tracked separately'
 lines.append(f'| DOCX-{i:03} | {text} | {location} | {status} |')
(r/'docs/milestones_traceability.md').write_text('\n'.join(lines),encoding='utf8')
