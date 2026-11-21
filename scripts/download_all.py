"""Authorized, revision-pinned download inventory. No patient data or hosted inference."""
import os,json,pathlib,urllib.request,urllib.error,hashlib,shutil,time,sys
from cache_budget import ensure_capacity
from huggingface_hub import hf_hub_download
ROOT=pathlib.Path(__file__).resolve().parents[1]
os.environ['HF_HUB_DISABLE_TELEMETRY']='1'
token_path=ROOT/'ubuzima-ai-docs/huggingface.txt'
if not token_path.exists(): token_path=ROOT.parent/'ubuzima-ai-docs/huggingface.txt'
token=token_path.read_text().strip() if token_path.exists() else None
headers={'Authorization':'Bearer '+token} if token else {}
manifest=ROOT/'model-manifests/models.json'
models=json.loads(manifest.read_text())
cache=ROOT/'model-cache/original';cache.mkdir(parents=True,exist_ok=True)
def save(): manifest.write_text(json.dumps(models,indent=2))
def request(url):return urllib.request.urlopen(urllib.request.Request(url,headers=headers),timeout=90)
# Preserve 18 GiB for Rust builds and conversions. All repos are inventoried before downloading.
for m in models:
 try:
  with request('https://huggingface.co/api/models/'+m['id']+('/revision/'+m['revision'] if m.get('revision') else '')+'?blobs=true') as f: info=json.load(f)
  previous={f['path']:f for f in m['files']} if m['revision']==info['sha'] else {};m['revision']=info['sha'];m['license']=info.get('cardData',{}).get('license','unspecified');m['gated']=info.get('gated',False)
  m['files']=[dict(previous.get(x['rfilename'],{}),path=x['rfilename'],bytes=x.get('size',0),sha256=x.get('lfs',{}).get('sha256')) for x in info.get('siblings',[])]
  m['variants']=[x['path'] for x in m['files'] if x['path'].endswith(('.pt','.pth','.safetensors','.h5','.keras','.tflite','.onnx','.bin'))]
  m['status']='inventoried';print(m['id'],len(m['files']),'files',flush=True)
 except urllib.error.HTTPError as e:m['status']='blocked: access';m['errors']=[f'HTTP {e.code} model metadata']
 except Exception as e:m['status']='failed';m['errors']=[type(e).__name__+': '+str(e).replace(token or '<unused>','[REDACTED]')]
 save()
# Small repositories first; avoid duplicate format copies and training-only assets, record exclusions.
for m in sorted(models,key=lambda x:sum(f.get('bytes',0) for f in x['files'])):
 folder=cache/m['id'].replace('/','--');folder.mkdir(exist_ok=True)
 for item in sorted(m['files'],key=lambda x:x['bytes']):
  name=item['path']; dest=folder/name
  if '..' in pathlib.PurePosixPath(name).parts:continue
  if any(t in name.lower() for t in ['optimizer','training_args','scheduler','rng_state','.git']):item['excluded']='training or git metadata';continue
  # MMS adapter export only needs kin, not the other 1100 adapters.
  if (name.startswith('vocabs/') and name!='vocabs/kin.txt') or ('/adapter.' in '/'+name and '.kin.' not in name):item['excluded']='non-kin adapter';continue
  try:
   dest.parent.mkdir(parents=True,exist_ok=True)
   if dest.exists() and dest.stat().st_size==item['bytes']:
    digest=hashlib.file_digest(dest.open('rb'),'sha256').hexdigest()
    expected=item.get('sha256') or item.get('actual_sha256')
    if not expected or digest==expected:
     item['downloaded']=True;item['actual_bytes']=dest.stat().st_size;item['actual_sha256']=digest;item.pop('error',None)
     continue
   if item['bytes']>shutil.disk_usage(ROOT).free-18*1024**3:raise RuntimeError('insufficient disk: retain 18 GiB build/conversion reserve')
   mobile_bytes=sum(p.stat().st_size for p in (ROOT/'model-cache/mobile').rglob('*') if p.is_file())
   # Reserve the measured supported runtime set plus the largest conversion workspace.
   reserve=max(0,9500000000-mobile_bytes)+4800000000
   ensure_capacity(item['bytes']+reserve)
   for attempt in range(3):
    try:
     hf_hub_download(repo_id=m['id'],filename=name,revision=m['revision'],local_dir=folder,token=token,force_download=dest.exists())
     break
    except Exception:
     if attempt==2:raise
     time.sleep(2)
   if item['bytes'] and dest.stat().st_size!=item['bytes']:raise ValueError('Downloaded size mismatch')
   item['downloaded']=True;item['actual_bytes']=dest.stat().st_size
   digest=hashlib.file_digest(dest.open('rb'),'sha256').hexdigest();item['actual_sha256']=digest
   if item['sha256'] and digest!=item['sha256']:raise ValueError('SHA256 mismatch')
   print(m['id'],name,item['actual_bytes'],flush=True)
  except urllib.error.HTTPError as e:item['downloaded']=False;item['error']=f'HTTP {e.code} resolve';m['errors'].append(name+': '+item['error'])
  except Exception as e:item['downloaded']=False;item['error']=type(e).__name__+': '+str(e).replace(token or '<unused>','[REDACTED]')
  save()
 m['status']='source downloaded; conversion needed' if all(f.get('downloaded') or f.get('excluded') for f in m['files']) and m['files'] else 'partial / blocked'
 save()
print('Download pass finished',flush=True)
