import time,pathlib,json,subprocess,sys
r=pathlib.Path(__file__).resolve().parents[1];s=r/'model-cache/original/Qwen--Qwen2.5-VL-3B-Instruct'
for _ in range(180):
 i=s/'model.safetensors.index.json'
 if i.exists() and all((s/f).exists() for f in set(json.loads(i.read_text())['weight_map'].values())):break
 time.sleep(10)
else:raise SystemExit('Qwen download not complete after 30 minutes')
subprocess.run([sys.executable,str(r/'scripts/convert_qwen.py')],check=True)
