import pathlib,subprocess,time
from cache_budget import ensure_capacity

root=pathlib.Path(__file__).resolve().parents[1]
registry=next((pathlib.Path.home()/'.cargo/registry/src').glob('*'))
converter=root/'vendor/llama.cpp/convert_hf_to_gguf.py'
import argparse,shutil
parser=argparse.ArgumentParser();parser.add_argument('--size',choices=['3','7'],default='3');args=parser.parse_args();size=args.size
import json,hashlib,sys
ready=root/'model-cache/mobile'/('qwen'+size+'-ready.json')
if ready.exists():
 record=json.loads(ready.read_text())
 source_revision=next(m['revision'] for m in json.loads((root/'model-manifests/models.json').read_text()) if m['id']==record['repo'])
 if record['source_revision']==source_revision and all((root/'model-cache/mobile'/a['file']).is_file() and (root/'model-cache/mobile'/a['file']).stat().st_size==a['bytes'] and hashlib.file_digest((root/'model-cache/mobile'/a['file']).open('rb'),'sha256').hexdigest()==a['sha256'] for a in record['artifacts']):
  print('Existing Qwen '+size+' artifacts verified; conversion skipped')
  raise SystemExit(0)
estimated=4800000000 if size=='3' else 11000000000
ensure_capacity(estimated)
if shutil.disk_usage(root).free-estimated<18*1024**3:raise SystemExit('Insufficient conversion space: estimate '+str(estimated)+' bytes plus 18 GiB reserve')
source=root/('model-cache/original/Qwen--Qwen2.5-VL-'+size+'B-Instruct')
# Fail clearly if source shards are missing; never substitute a base or third-party checkpoint.
import json,sys
index=source/'model.safetensors.index.json'
if not index.exists():raise SystemExit('Qwen source download incomplete: no tensor index')
files=set(json.loads(index.read_text())['weight_map'].values())
if any(not (source/f).exists() for f in files):raise SystemExit('Qwen source download incomplete: missing shard')
for extra in [[],['--mmproj']]:
 name='qwen'+size+('-mmproj.gguf' if extra else '.gguf')
 command=[sys.executable,str(converter),str(source),'--outfile',str(root/'model-cache/mobile'/(name+'.partial')),'--outtype','f16' if extra else 'q8_0',*extra]
 subprocess.run(command,check=True)
 (root/"model-cache/mobile"/(name+".partial")).replace(root/"model-cache/mobile"/name)


subprocess.run([sys.executable,str(root/"scripts/mark_qwen_ready.py"),size],check=True)
