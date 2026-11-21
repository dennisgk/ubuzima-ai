import pathlib,json,hashlib,onnx
r=pathlib.Path('.');models=json.loads((r/'model-manifests/models.json').read_text());all_artifacts=[]
for m in models:
 artifacts=list(m['native_artifacts'])
 for rel in list(artifacts):
  path=r/rel
  if path.suffix=='.onnx' and path.exists():
   graph=onnx.load(str(path),load_external_data=False)
   for tensor in graph.graph.initializer:
    for entry in tensor.external_data:
     if entry.key=='location':artifacts.append((path.parent/entry.value).as_posix())
 records=[]
 for rel in sorted(set(artifacts)):
  path=r/rel
  if path.exists():records.append({'path':rel,'bytes':path.stat().st_size,'sha256':hashlib.file_digest(path.open('rb'),'sha256').hexdigest()})
 all_artifacts.append({'id':m['id'],'revision':m['revision'],'license':m['license'],'windows_native_output':m['windows_inference'],'ios_tested':False,'artifacts':records})
(r/'model-manifests/mobile-artifacts.json').write_text(json.dumps(all_artifacts,indent=2))
