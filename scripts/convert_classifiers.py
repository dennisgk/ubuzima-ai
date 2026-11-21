"""Development-only conversion. Exact source state dicts; numerical parity on fixed synthetic inputs."""
from cache_budget import ensure_capacity
ensure_capacity(130000000)
import pathlib,json,time,hashlib
import numpy as np,torch,onnxruntime as ort
from torchvision.models import efficientnet_b0,resnet50
ROOT=pathlib.Path(__file__).resolve().parents[1]
torch.set_num_threads(4)
out=ROOT/'model-cache/mobile';out.mkdir(parents=True,exist_ok=True)
reports=[]
for repo,name in [('RevelaCap/clinical-skin-condition-v1','rash'),('nsr51324/Oral_Diseases_Image_Classification','oral')]:
 try:
  folder=ROOT/'model-cache/original'/repo.replace('/','--')
  if name=='rash':
   labels={v:k for k,v in json.loads((folder/'class_to_idx.json').read_text()).items()}
   model=efficientnet_b0(weights=None);model.classifier[1]=torch.nn.Linear(model.classifier[1].in_features,5)
   state=torch.load(folder/'best_model.pth',map_location='cpu',weights_only=True);model.load_state_dict(state.get('state_dict',state.get('model_state_dict',state)))
  else:
   ckpt=torch.load(folder/'checkpoints/best_model.pth',map_location='cpu',weights_only=True)
   labels=dict(enumerate(ckpt['class_names']));model=resnet50(weights=None);model.fc=torch.nn.Sequential(torch.nn.Dropout(.3),torch.nn.Linear(model.fc.in_features,6));model.load_state_dict(ckpt['state_dict'])
  model.eval();x=torch.linspace(-2,2,3*224*224).reshape(1,3,224,224)
  target=out/(name+'.onnx');torch.onnx.export(model,x,str(target),input_names=['pixel_values'],output_names=['logits'],opset_version=17,dynamo=False)
  session=ort.InferenceSession(str(target),providers=['CPUExecutionProvider']);errors=[]
  for seed in range(5):
   torch.manual_seed(seed);x=torch.randn(1,3,224,224)
   with torch.inference_mode():reference=model(x).numpy()
   actual=session.run(None,{'pixel_values':x.numpy()})[0];errors.append(float(np.max(np.abs(reference-actual))))
  assert max(errors)<1e-4,errors
  metadata={'repo':repo,'labels':[labels[i] for i in range(len(labels))],'input_size':224,'mean':[.485,.456,.406],'std':[.229,.224,.225],'preprocessing_version':'rgb-resize-bilinear-imagenet-v1','normalization':'softmax','sha256':hashlib.file_digest(target.open('rb'),'sha256').hexdigest(),'max_logit_error':max(errors),'parity_inputs':'5 seeded synthetic normalized tensors; not clinical validation'}
  target.with_suffix('.json').write_text(json.dumps(metadata,indent=2));reports.append({'name':name,'status':'passed source-to-ONNX tensor parity',**metadata});print(name,max(errors),flush=True)
  del model,session
 except Exception as e:reports.append({'repo':repo,'status':'failed','error':str(e)});print(repo,type(e).__name__,str(e),flush=True)
(ROOT/'reports/conversion_parity.json').write_text(json.dumps(reports,indent=2))

