import json,pathlib,hashlib,sys
r=pathlib.Path(__file__).resolve().parents[1];models=json.loads((r/'model-manifests/models.json').read_text())
evidence={
 'RevelaCap/clinical-skin-condition-v1':('reports/native_smoke.json',['rash.onnx','rash.json']),
 'nsr51324/Oral_Diseases_Image_Classification':('reports/native_smoke.json',['oral.onnx','oral.json']),
 'Qwen/Qwen2.5-VL-3B-Instruct':('reports/qwen_smoke.json',['qwen3.gguf','qwen3-mmproj.gguf']),
 'Qwen/Qwen2.5-VL-7B-Instruct':('reports/qwen7_smoke.json',['qwen7.gguf','qwen7-mmproj.gguf','qwen7-ready.json']),
 'diddoe/skin-lesion-classifiers':('reports/diddoe_native_smoke.json',['diddoe-v1.onnx','diddoe-v1.json','diddoe-v2.onnx','diddoe-v2.json']),
 'facebook/nllb-200-distilled-600M':('reports/translation_smoke.json',['nllb.onnx','nllb-tokenizer.json']),
 'facebook/mms-tts-kin':('reports/tts_native_smoke.json',['mms-tts.onnx','mms-tts-tokenizer.json']),
 'MrCzaro/Pressure_sore_classifier_YOLO':('reports/pressure_native_smoke.json',[p.name for p in (r/'model-cache/mobile').glob('*YOLO*.onnx')])}
reasons={
 'badrex/w2v-bert-2.0-kinyarwanda-asr':'Native feature extraction / CTC ONNX export and ASR adapter not implemented.',
 'leophill/whisper-large-v3-turbo-sw-kinyarwanda':'Exact fine-tune GGML conversion / whisper runtime not implemented.',
 'facebook/mms-1b-all':'kin adapter downloaded; adapter-specific ONNX export / runtime not implemented.',
 'QianGroup/willie-weights':'Original architecture definitions unavailable at the model card literal <GITHUB_ORG>/<REPO> placeholder link; custom F2DCA/WA-CSA/MoE pipeline cannot be faithfully reconstructed from the card alone. Source variants individually inventoried; downloads preserve an 18 GiB filesystem reserve; no fixed cache cap.',
 'Qwen/Qwen2.5-VL-7B-Instruct':'CPU text/image native smoke passed. GPU offload, clinical evaluation and iOS device verification pending.',
 'Radubotchway/dermaid-skin-condition-classifier':'Exact Keras architecture + full H5 exported to ONNX; five tensor parity tests passed using Keras Torch backend. Native adapter and TensorFlow cross-backend validation pending.',
 'skintaglabs/siglip-skin-lesion-classifier':'End-to-end SigLIP and distinct binary/condition heads not ported; no binary scores derived from condition head.',
 'diddoe/skin-lesion-classifiers':'Two CNN variants exported from pinned original code with exact recorded class order. Four KAN variants native export pending; no substitution.',
 'RuthvikBandari/DiaFoot.AI':'Custom DINOv2 classifier/UPerNet reconstruction and conditional segmentation not ported.'}
lines=['# Actual model coverage','', 'Download completion, export parity and native execution are distinct. Native passes below use synthetic images, brief language inputs or arbitrary TTS text. They are not clinical validation. iOS inference has not been tested for any model. Missing engineering is listed separately from HTTP access and disk-budget blockers.','', '| Repository / source variant | Download | Export / native evidence | Preprocessing / schema | iOS | Unresolved |','|---|---|---|---|---|---|']
working=0
for m in models:
 test,artifacts=evidence.get(m['id'],('',[]));passed=bool(test and (r/test).exists());working+=passed
 failure=[]
 for f in m['files']:
  if f.get('error') and not f.get('downloaded'):failure.append(f['path']+': '+f['error']+'; required bytes='+str(f['bytes']))
 failure+=m.get('errors',[])
 reason='; '.join(failure) or reasons.get(m['id'],'Additional image-resize/semantic/listening/clinical evaluation pending.')
 if m['id']=='facebook/mms-tts-kin':reason+=' Fixed seed 1234 only; waveform fidelity/listening review pending.'
 if m['id']=='facebook/nllb-200-distilled-600M':reason+=' Greedy 64-token limit, human semantic review pending; greeting outputs can be inaccurate.'
 variants=[f['path'] for f in m['files'] if not f.get('excluded') and f['path'].endswith(('.pt','.pth','.safetensors','.bin','.keras','.h5','.pkl','.tflite'))] or ['repository / required checkpoint']
 lookup={f['path']:f for f in m['files']}
 for variant in variants:
  f=lookup.get(variant,{})
  download='yes' if f.get('downloaded') else ('access/size blocked' if f.get('error') else m['status'])
  variant_passed=passed and (m['id']!='diddoe/skin-lesion-classifiers' or variant.startswith(('custom_cnn_v1/','custom_cnn_v2/')))
  native=('Native output passed: `'+test+'`') if variant_passed else 'No native infer pass'
  preprocessing='Exact source tensors / native pipeline tested; image resize parity pending' if passed and m['id'] in ['RevelaCap/clinical-skin-condition-v1','nsr51324/Oral_Diseases_Image_Classification','MrCzaro/Pressure_sore_classifier_YOLO'] else ('Runtime output available; see JSON/parity report' if passed else 'Pending')
  escape=lambda x:str(x).replace('|','\\|').replace('\n',' ')
  lines.append('| '+' | '.join(map(escape,[m['id']+' / '+variant,download,native,preprocessing,'Not tested',reason]))+' |')
 m['native_status']='tested native output on Windows; validation limits in report' if passed else 'not implemented / unavailable'
 m['windows_inference']=passed;m['ios_inference']=False;m['original_cache']='model-cache/original/'+m['id'].replace('/','--');m['native_artifacts']=['model-cache/mobile/'+a for a in artifacts];m['native_evidence']=test or None;m['variants']=variants
 if '--refresh-manifest' in sys.argv:pass
(r/'reports/model_matrix.md').write_text('\n'.join(lines),encoding='utf8')
if '--refresh-manifest' in sys.argv:(r/'model-manifests/models.json').write_text(json.dumps(models,indent=2),encoding='utf8')
summary={'repositories':len(models),'native_output_repositories':working,'native_unavailable_repositories':len(models)-working,'source_complete_repositories':sum(m['status'].startswith('source downloaded') for m in models),'source_cache_bytes':sum(p.stat().st_size for p in (r/'model-cache/original').rglob('*') if p.is_file()),'mobile_artifact_bytes':sum(p.stat().st_size for p in (r/'model-cache/mobile').rglob('*') if p.is_file()),'ios_tested':0}
(r/'reports/model_summary.json').write_text(json.dumps(summary,indent=2));print(json.dumps(summary))
