"""Build native speech DLL and convert the exact downloaded Whisper fine-tune."""
import hashlib
import json
import pathlib
import shutil
import subprocess
import sys
from cache_budget import ensure_capacity

r = pathlib.Path(__file__).resolve().parents[1]
ensure_capacity(1_800_000_000 if not (r/'model-cache/mobile/whisper-kin.bin').exists() else 0)
(r/'target/release').mkdir(parents=True,exist_ok=True)
assert subprocess.check_output(['git','-C',str(r/'vendor/whisper.cpp'),'rev-parse','HEAD'],text=True).strip() == '5eaee0cc9024eb9e9a99469199920c8b7f5cb9ec'
# Use the same portable CUDA toolkit as resident Qwen.
import os
vswhere = pathlib.Path(os.environ.get('ProgramFiles(x86)', 'C:/Program Files (x86)'))/'Microsoft Visual Studio/Installer/vswhere.exe'
vs = subprocess.check_output([str(vswhere),'-latest','-products','*','-requires','Microsoft.VisualStudio.Component.VC.Tools.x86.x64','-property','installationPath'],text=True).strip()
vcvars = pathlib.Path(vs)/'VC/Auxiliary/Build/vcvars64.bat'
raw = subprocess.check_output(f'cmd.exe /d /c call "{vcvars}" >nul && set',text=True)
env = os.environ.copy()
for line in raw.splitlines():
    if '=' in line and not line.startswith('='):
        key,value=line.split('=',1);env[key]=value
cuda = r/'vendor/cuda'
env['CUDA_PATH']=str(cuda)
env['PATH']=str(cuda/'bin')+os.pathsep+env.get('Path',env.get('PATH',''))
build = r/'target/speech-cuda'
subprocess.run(['cmake','-S',str(r/'native/speech'),'-B',str(build),'-G','Ninja','-DCMAKE_BUILD_TYPE=Release',f'-DCMAKE_CUDA_COMPILER={cuda / "bin/nvcc.exe"}','-DCMAKE_CUDA_ARCHITECTURES=89','-DGGML_CUDA_FA_QUANTS=f16-f16'],check=True,env=env)
subprocess.run(['cmake','--build',str(build),'--target','ubuzima-whisper','--parallel',str(min(12,os.cpu_count() or 4))],check=True,env=env)
dll = build/'ubuzima-whisper.dll'
shutil.copy2(dll,r/'target/release/ubuzima-whisper.dll')
out = r/'model-cache/mobile'
target = out/'whisper-kin.bin'
if not target.exists():
    subprocess.run([sys.executable,str(r/'vendor/whisper.cpp/models/convert-h5-to-ggml.py'),str(r/'model-cache/original/leophill--whisper-large-v3-turbo-sw-kinyarwanda'),str(r/'vendor/openai-whisper'),str(out)],check=True)
    (out/'ggml-model.bin').replace(target)
models = json.loads((r/'model-manifests/models.json').read_text())
metadata = {'model':'leophill/whisper-large-v3-turbo-sw-kinyarwanda','revision':next(m['revision'] for m in models if m['id']=='leophill/whisper-large-v3-turbo-sw-kinyarwanda'),'converter_revision':'5eaee0cc9024eb9e9a99469199920c8b7f5cb9ec','openai_whisper_assets_revision':'86098128c0b4f24f0e2aa2994de830614b474227','sha256':hashlib.file_digest(target.open('rb'),'sha256').hexdigest(),'bytes':target.stat().st_size,'kinyarwanda_proxy_language':'sw','sample_rate':16000,'precision':'f16 weights, f32 small tensors','native_dll_sha256':hashlib.file_digest(dll.open('rb'),'sha256').hexdigest()}
target.with_suffix('.json').write_text(json.dumps(metadata,indent=2),encoding='utf8')
print('Whisper native DLL and exact checkpoint installed',flush=True)
