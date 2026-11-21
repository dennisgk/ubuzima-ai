"""Install Microsoft's DirectML ONNX runtime alongside the Windows application."""
from pathlib import Path
import urllib.request,zipfile,hashlib,json,shutil
r=Path(__file__).resolve().parents[1];root=r/'vendor/onnxruntime-directml';root.mkdir(exist_ok=True)
packages=[('microsoft.ml.onnxruntime.directml','1.23.0','runtime.nupkg'),('microsoft.ai.directml','1.15.4','directml.nupkg')]
manifest=[]
for package,version,name in packages:
 p=root/name;url=f'https://api.nuget.org/v3-flatcontainer/{package}/{version}/{package}.{version}.nupkg'
 if not p.exists() or not zipfile.is_zipfile(p): urllib.request.urlretrieve(url,p)
 with zipfile.ZipFile(p) as z:
  for entry in z.namelist():
   low=entry.lower()
   if (('runtimes/win-x64/native/' in low and low.endswith('.dll')) or low.endswith('/x64-win/directml.dll') or low.endswith('/x64/directml.dll')):
    dest=root/Path(entry).name;dest.write_bytes(z.read(entry));print('Installed',dest.name,flush=True)
 manifest.append({'package':package,'version':version,'url':url,'sha256':hashlib.file_digest(p.open('rb'),'sha256').hexdigest()})
for name in ['onnxruntime.dll','onnxruntime_providers_shared.dll','DirectML.dll']:
 shutil.copy2(root/name,r/'target/release'/name)
(root/'manifest.json').write_text(json.dumps(manifest,indent=2))
