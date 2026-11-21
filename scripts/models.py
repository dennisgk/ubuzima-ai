import pathlib,json,hashlib,sys,shutil
r=pathlib.Path(__file__).resolve().parents[1]
command=sys.argv[1] if len(sys.argv)>1 else 'list_models'
models=json.loads((r/'model-manifests/models.json').read_text())
if command=='list_models':
 for m in models:print(m['id'],m['status'])
elif command in ['verify_all','verify_hashes']:
 failures=[];count=0
 for m in models:
  folder=r/'model-cache/original'/m['id'].replace('/','--')
  for f in m['files']:
   if not f.get('downloaded'):continue
   path=folder/f['path']
   if not path.exists():failures.append(str(path)+': missing');continue
   if path.stat().st_size!=f.get('actual_bytes',f['bytes']):failures.append(str(path)+': size mismatch');continue
   digest=hashlib.file_digest(path.open('rb'),'sha256').hexdigest()
   if digest!=f.get('actual_sha256',f.get('sha256')):failures.append(str(path)+': SHA256 mismatch')
   count+=1
 report={'checked':count,'failures':failures};(r/'reports/hash_verification.json').write_text(json.dumps(report,indent=2));print(json.dumps(report));sys.exit(bool(failures))
elif command=='clean_unused':
 # A reviewable inventory, never delete requested checkpoints implicitly.
 for p in (r/'model-cache').rglob('*.partial'):print(p.relative_to(r),p.stat().st_size)
 print('Partial files listed only. Download resumption uses these; no files were deleted.')
elif command=='smoke_all':
 import subprocess
 exe=r/'target/release/ubuzima-windows.exe'
 for flag in ['--smoke','--pressure-smoke','--diddoe-smoke','--qwen-smoke','--qwen7-smoke','--translation-smoke','--tts-smoke']:
  result=subprocess.run([str(exe),flag],cwd=r)
  if result.returncode:raise SystemExit(result.returncode)
 print('Only implemented native runtimes smoke-tested; unimplemented catalog entries remain explicitly unavailable.')
else:raise SystemExit('Unknown command')
