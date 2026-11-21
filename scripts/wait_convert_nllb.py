import pathlib,time,subprocess,sys
r=pathlib.Path(__file__).resolve().parents[1]
for _ in range(240):
 if (r/'model-cache/mobile/qwen3-mmproj.gguf').exists() and (r/'reports/yolo_parity.json').exists():break
 time.sleep(10)
else:raise SystemExit('Prerequisite conversions did not finish')
subprocess.run([sys.executable,str(r/'scripts/convert_nllb.py')],check=True)
