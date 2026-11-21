import subprocess,sys,pathlib,json
r=pathlib.Path(__file__).resolve().parents[1]
reports=[]
for command in [['convert_classifiers.py'],['convert_diddoe.py'],['convert_yolo.py'],['convert_qwen.py','--size','3'],['convert_qwen.py','--size','7'],['convert_nllb.py'],['convert_tts.py']]:
 script=command[0]
 p=subprocess.run([sys.executable,str(r/'scripts'/script),*command[1:]],cwd=r);reports.append({'converter':' '.join(command),'exit_code':p.returncode})
(r/'reports/conversion_attempts.json').write_text(json.dumps(reports,indent=2))
# Do not claim generic conversion can infer a repository's custom architecture.
print('Other checkpoint architectures still require dedicated exports; see reports/model_matrix.md')

if any(r["exit_code"] for r in reports):raise SystemExit(1)
