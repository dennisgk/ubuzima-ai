from huggingface_hub import snapshot_download
from pathlib import Path
import json,os
os.environ['HF_HUB_DISABLE_TELEMETRY']='1'
r=Path(__file__).resolve().parents[1]
t=(r.parent/'ubuzima-ai-docs/huggingface.txt').read_text().strip()
m=next(m for m in json.loads((r/'model-manifests/models.json').read_text()) if m['id']=='Qwen/Qwen2.5-VL-3B-Instruct')
snapshot_download(m['id'],revision=m['revision'],local_dir=r/'model-cache/original/Qwen--Qwen2.5-VL-3B-Instruct',token=t,max_workers=2)
