import pathlib,json,time
from cache_budget import ensure_capacity
ensure_capacity(850000000)
from ultralytics import YOLO
import torch,numpy as np,onnxruntime as ort
r=pathlib.Path(__file__).resolve().parents[1];out=r/'model-cache/mobile';reports=[]
for path in (r/'model-cache/original/MrCzaro--Pressure_sore_classifier_YOLO').rglob('*.pt'):
 try:
  model=YOLO(str(path));model.model.eval();torch.set_num_threads(4)
  target=out/(path.stem+'.onnx')
  torch.onnx.export(model.model,torch.zeros(1,3,224,224),str(target),input_names=['pixel_values'],output_names=['probabilities'],opset_version=17,dynamo=False)
  session=ort.InferenceSession(str(target),providers=['CPUExecutionProvider']);errors=[]
  for seed in range(3):
   torch.manual_seed(seed);x=torch.rand(1,3,224,224)
   with torch.inference_mode():ref=model.model(x);ref=ref[0] if isinstance(ref,tuple) else ref
   actual=session.run(None,{'pixel_values':x.numpy()})[0];errors.append(float(np.max(np.abs(actual-ref.numpy()))))
  assert max(errors)<1e-4,errors
  metadata={'repo':'MrCzaro/Pressure_sore_classifier_YOLO','labels':[model.names[i] for i in range(len(model.names))],'input_size':224,'mean':[0,0,0],'std':[1,1,1],'preprocessing_version':'yolo-center-crop-bilinear-224-v1','normalization':'native_probabilities','max_probability_error':max(errors)}
  target.with_suffix('.json').write_text(json.dumps(metadata,indent=2));reports.append({'file':path.name,'status':'tensor parity passed',**metadata});print(path.name,metadata,flush=True)
  del model,session
 except Exception as e:reports.append({'file':path.name,'status':'failed','error':str(e)});print(path.name,type(e).__name__,str(e),flush=True)
(r/'reports/yolo_parity.json').write_text(json.dumps(reports,indent=2))
