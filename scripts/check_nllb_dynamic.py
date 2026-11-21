import pathlib,json,torch,numpy as np,onnxruntime as ort
from transformers import AutoTokenizer,AutoModelForSeq2SeqLM
r=pathlib.Path(__file__).resolve().parents[1];s=r/'model-cache/original/facebook--nllb-200-distilled-600M';torch.set_num_threads(4)
m=AutoModelForSeq2SeqLM.from_pretrained(s,local_files_only=True,attn_implementation='eager').eval();t=AutoTokenizer.from_pretrained(s,src_lang='eng_Latn',local_files_only=True);session=ort.InferenceSession(str(r/'model-cache/mobile/nllb.onnx'),providers=['CPUExecutionProvider']);results=[]
for text in ['Hello.','I do not have a fever.']:
 x=t(text,return_tensors='pt');d=torch.tensor([[2,t.convert_tokens_to_ids('fra_Latn')]])
 for step in range(4):
  with torch.inference_mode():ref=m(**x,decoder_input_ids=d,use_cache=False).logits.numpy()
  actual=session.run(None,{'input_ids':x['input_ids'].numpy(),'attention_mask':x['attention_mask'].numpy(),'decoder_input_ids':d.numpy()})[0];error=float(np.max(np.abs(actual-ref)));a=int(actual[0,-1].argmax());expected=int(ref[0,-1].argmax());results.append({'text':text,'decoder_length':d.shape[1],'max_error':error,'onnx_token':a,'source_token':expected,'onnx_piece':t.decode([a]),'source_piece':t.decode([expected])});print(results[-1],flush=True);d=torch.cat([d,torch.tensor([[expected]])],dim=1)
(r/'reports/nllb_dynamic_parity.json').write_text(json.dumps(results,indent=2))
