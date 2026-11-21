"""Run CLI-only model checks and sample actual NVIDIA GPU usage."""
import json
import pathlib
import subprocess
import time
r=pathlib.Path(__file__).resolve().parents[1]
def gpu():
    row=subprocess.check_output(['nvidia-smi','--query-gpu=memory.used,utilization.gpu','--format=csv,noheader,nounits'],text=True).strip().split(',')
    return {'used_mib':int(row[0]),'utilization_percent':int(row[1])}
results=[]
for flag in ['--resident-smoke','--stream-smoke','--workflow-smoke','--qwen7-smoke','--smoke']:
    before=gpu();samples=[];start=time.perf_counter()
    with (r/'reports'/('gpu-'+flag[2:]+'.log')).open('w',encoding='utf8')as log:
        process=subprocess.Popen([str(r/'target/release/ubuzima-windows.exe'),flag],cwd=r,stdout=log,stderr=subprocess.STDOUT,creationflags=subprocess.CREATE_NO_WINDOW)
        while process.poll()is None:
            samples.append(gpu());time.sleep(.5)
        code=process.wait()
    record={'test':flag,'pid':process.pid,'exit_code':code,'seconds':time.perf_counter()-start,'gpu_before':before,'peak_total_used_mib':max([before['used_mib']]+[s['used_mib']for s in samples]),'peak_utilization_percent':max([0]+[s['utilization_percent']for s in samples]),'gpu_after':gpu(),'measurement':'nvidia-smi whole-GPU allocation/utilization; not a per-model WDDM allocation counter'}
    results.append(record);(r/'reports/gpu_native_checks.json').write_text(json.dumps(results,indent=2),encoding='utf8');print(flag,record,flush=True)
    if code:raise SystemExit(code)
    if flag!='--smoke' and record['peak_total_used_mib']-before['used_mib']<2000:raise SystemExit('Expected actual Qwen VRAM allocation was not observed')
