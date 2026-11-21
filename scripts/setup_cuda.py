"""Portable CUDA compiler/runtime from NVIDIA's SHA256-pinned redistributables.

No Windows installer, GUI, registry changes or driver changes.
"""
import concurrent.futures
import hashlib
import json
import pathlib
import shutil
import urllib.request
import zipfile

r=pathlib.Path(__file__).resolve().parents[1]
url='https://developer.download.nvidia.com/compute/cuda/redist/'
with urllib.request.urlopen(url+'redistrib_12.9.1.json') as response: manifest=json.load(response)
destination=r/'vendor/cuda';destination.mkdir(parents=True,exist_ok=True)
archives=r/'vendor/cuda-downloads';archives.mkdir(exist_ok=True)
def install(component):
    data=manifest[component]['windows-x86_64'];archive=archives/(component+'.zip')
    if not archive.exists() or hashlib.file_digest(archive.open('rb'),'sha256').hexdigest()!=data['sha256']:
        urllib.request.urlretrieve(url+data['relative_path'],archive)
    assert hashlib.file_digest(archive.open('rb'),'sha256').hexdigest()==data['sha256']
    with zipfile.ZipFile(archive) as z:
        for entry in z.infolist():
            parts=pathlib.PurePosixPath(entry.filename).parts[1:]
            if not parts or entry.is_dir():continue
            target=(destination/pathlib.Path(*parts)).resolve()
            assert target.is_relative_to(destination.resolve())
            if len(parts)==1: target=destination/'licenses'/component/parts[0]
            target.parent.mkdir(parents=True,exist_ok=True)
            with z.open(entry) as source,target.open('wb')as output:shutil.copyfileobj(source,output)
    print('Installed',component,data['size'],flush=True)
    archive.unlink() # Only the verified temporary ZIP created by this script.
    return {'component':component,'source':data['relative_path'],'sha256':data['sha256']}
with concurrent.futures.ThreadPoolExecutor(max_workers=3) as pool: installed=list(pool.map(install,['cuda_cccl','cuda_cudart','cuda_nvcc','libcublas']))
(destination/'version.json').write_text(json.dumps({'cuda':{'name':'CUDA SDK','version':'12.9.1'}}))
(destination/'manifest.json').write_text(json.dumps({'release':'12.9.1','source':url,'components':installed},indent=2))
for folder in ['bin','lib/x64']:
    for dll in (destination/folder).glob('*.dll'):shutil.copy2(dll,r/'target/release'/dll.name)
import clang
clang_source=pathlib.Path(clang.__file__).parent/'native'
clang_target=r/'vendor/clang-runtime';clang_target.mkdir(exist_ok=True)
for dll in clang_source.glob('*.dll'):shutil.copy2(dll,clang_target/dll.name)
print('Portable CUDA and libclang ready',flush=True)
