"""Export exact NLLB without KV cache. Development-only; slower native greedy decoding is intentional."""
from cache_budget import ensure_capacity
ensure_capacity(3000000000)
import pathlib,json,shutil,time
import torch,onnxruntime as ort,numpy as np
from transformers import AutoModelForSeq2SeqLM,AutoTokenizer
r=pathlib.Path(__file__).resolve().parents[1];s=r/'model-cache/original/facebook--nllb-200-distilled-600M';out=r/'model-cache/mobile';torch.set_num_threads(4)
print('Loading exact NLLB source',flush=True)
model=AutoModelForSeq2SeqLM.from_pretrained(s,local_files_only=True,attn_implementation='eager').eval()
tokenizer=AutoTokenizer.from_pretrained(s,local_files_only=True,src_lang='eng_Latn')
class Forward(torch.nn.Module):
 def __init__(self,m):super().__init__();self.m=m
 def forward(self,input_ids,attention_mask,decoder_input_ids):return self.m(input_ids=input_ids,attention_mask=attention_mask,decoder_input_ids=decoder_input_ids,use_cache=False,return_dict=False)[0]
x=tokenizer('I do not have a fever.',return_tensors='pt');d=torch.tensor([[2,tokenizer.convert_tokens_to_ids('fra_Latn')]])
print('Exporting NLLB full forward pass',flush=True)
torch.onnx.export(Forward(model).eval(),(x['input_ids'],x['attention_mask'],d),str(out/'nllb.onnx'),input_names=['input_ids','attention_mask','decoder_input_ids'],output_names=['logits'],dynamic_axes={'input_ids':{0:'batch',1:'source_length'},'attention_mask':{0:'batch',1:'source_length'},'decoder_input_ids':{0:'batch',1:'target_length'},'logits':{0:'batch',1:'target_length'}},opset_version=17,dynamo=False)
with torch.inference_mode():reference=model.eval()(**x,decoder_input_ids=d,use_cache=False).logits.numpy()
del model
session=ort.InferenceSession(str(out/'nllb.onnx'),providers=['CPUExecutionProvider'])
actual=session.run(None,{'input_ids':x['input_ids'].numpy(),'attention_mask':x['attention_mask'].numpy(),'decoder_input_ids':d.numpy()})[0];error=float(np.max(np.abs(reference-actual)));assert error<1e-3,error
shutil.copyfile(s/'tokenizer.json',out/'nllb-tokenizer.json')
(r/'reports/nllb_parity.json').write_text(json.dumps({'max_logit_error':error,'test':'one clinical negation, single decoder pass; additional semantic review pending','status':'passed' if error<1e-3 else 'failed'},indent=2))
print('NLLB exported, parity',error,flush=True)

