"""Exact MMS-TTS export attempt; no substitute checkpoint. Stochastic waveform parity is reported separately."""
from cache_budget import ensure_capacity
ensure_capacity(200000000)
import pathlib,json,torch,onnx,onnxruntime as ort,numpy as np
from transformers import VitsModel,AutoTokenizer
r=pathlib.Path(__file__).resolve().parents[1];s=r/'model-cache/original/facebook--mms-tts-kin';o=r/'model-cache/mobile';torch.set_num_threads(4)
model=VitsModel.from_pretrained(s,local_files_only=True).eval();tokenizer=AutoTokenizer.from_pretrained(s,local_files_only=True)
class Waveform(torch.nn.Module):
 def __init__(self,m):super().__init__();self.m=m
 def forward(self,input_ids,attention_mask):return self.m(input_ids=input_ids,attention_mask=attention_mask,return_dict=False)[0]
x=tokenizer('Muraho.',return_tensors='pt');torch.manual_seed(1234)
try:
 torch.onnx.export(Waveform(model).eval(),(x['input_ids'],x['attention_mask']),str(o/'mms-tts.onnx'),input_names=['input_ids','attention_mask'],output_names=['waveform'],dynamic_axes={'input_ids':{1:'text_length'},'attention_mask':{1:'text_length'},'waveform':{1:'samples'}},opset_version=17,dynamo=False)
 graph=onnx.load(o/'mms-tts.onnx')
 for node in graph.graph.node:
  if node.op_type in ['RandomNormal','RandomNormalLike','RandomUniform','RandomUniformLike']:node.attribute.append(onnx.helper.make_attribute('seed',1234.0))
 onnx.save(graph,o/'mms-tts.onnx')
 results=[]
 for phrase in ['Muraho.','Ubuzima bwawe ni ingenzi.','Ni ryari byatangiye?']:
  inputs=tokenizer(phrase,return_tensors='pt');session=ort.InferenceSession(str(o/'mms-tts.onnx'),providers=['CPUExecutionProvider']);wave=session.run(None,{k:v.numpy() for k,v in inputs.items()})[0]
  assert wave.size>1600 and np.isfinite(wave).all()
  results.append({'text':phrase,'samples':int(wave.size),'duration_seconds':wave.size/16000,'rms':float(np.sqrt(np.mean(wave**2)))})
 (o/'mms-tts-tokenizer.json').write_text(json.dumps({'vocab':json.loads((s/'vocab.json').read_text(encoding='utf8')),'config':json.loads((s/'tokenizer_config.json').read_text(encoding='utf8')),'sample_rate':16000,'seed':1234},indent=2))
 (r/'reports/tts_export.json').write_text(json.dumps({'status':'ONNX waveform execution only; source stochastic parity and listening review pending','tests':results},indent=2));print(results,flush=True)
except Exception as e:
 (r/'reports/tts_export.json').write_text(json.dumps({'status':'failed','error':str(e)},indent=2));raise

