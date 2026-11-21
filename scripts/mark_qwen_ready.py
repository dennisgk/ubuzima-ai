import pathlib,json,hashlib,sys,subprocess
r=pathlib.Path(__file__).resolve().parents[1];size=sys.argv[1] if len(sys.argv)>1 else '3'
if size not in ['3','7']:raise SystemExit('Use 3 or 7')
repo='Qwen/Qwen2.5-VL-'+size+'B-Instruct';m=next(m for m in json.loads((r/'model-manifests/models.json').read_text()) if m['id']==repo)
artifacts=[]
for name in ['qwen'+size+'.gguf','qwen'+size+'-mmproj.gguf']:
 p=r/'model-cache/mobile'/name
 with p.open('rb') as f:
  if f.read(4)!=b'GGUF' or p.stat().st_size<1000000:raise SystemExit('Invalid GGUF '+name)
  f.seek(0);digest=hashlib.file_digest(f,'sha256').hexdigest()
 artifacts.append({'file':name,'bytes':p.stat().st_size,'sha256':digest})
report={'repo':repo,'source_revision':m['revision'],'converter_revision':subprocess.check_output(['git','-C',str(r/'vendor/llama.cpp'),'rev-parse','HEAD'],text=True).strip(),'artifacts':artifacts,'inference_tested':False}
(r/'model-cache/mobile'/('qwen'+size+'-ready.json')).write_text(json.dumps(report,indent=2))
print(repo,'GGUF/projector verified for native testing')
