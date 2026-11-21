"""Install revision-pinned multilingual Whisper Small without replacing the Kinyarwanda fine-tune."""
from pathlib import Path
import urllib.request,json,hashlib
r=Path(__file__).resolve().parents[1];repo='ggerganov/whisper.cpp'
m=json.load(urllib.request.urlopen('https://huggingface.co/api/models/'+repo+'?blobs=true'))
f=next(x for x in m['siblings'] if x['rfilename']=='ggml-small.bin');p=r/'model-cache/mobile/whisper-small.bin'
if not p.exists() or p.stat().st_size != f['size']:urllib.request.urlretrieve('https://huggingface.co/'+repo+'/resolve/'+m['sha']+'/ggml-small.bin',p)
assert hashlib.file_digest(p.open('rb'),'sha256').hexdigest()==f['lfs']['sha256']
p.with_suffix('.json').write_text(json.dumps({'model':'openai/whisper-small','distribution':repo,'revision':m['sha'],'sha256':f['lfs']['sha256'],'bytes':p.stat().st_size}))
print('Whisper Small installed',p.stat().st_size,flush=True)
