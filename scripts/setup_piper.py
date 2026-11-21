"""Install exact, pinned local EN/FR voices and the native phonemizer runtime."""
import hashlib
import json
import pathlib
import shutil
import urllib.request
import zipfile
from huggingface_hub import hf_hub_download

r = pathlib.Path(__file__).resolve().parents[1]
(r/'target/release').mkdir(parents=True,exist_ok=True)
folder = r/'model-cache/mobile/piper'
folder.mkdir(parents=True,exist_ok=True)
archive = r/'vendor/piper_windows_amd64.zip'
if not archive.exists():
    urllib.request.urlretrieve('https://github.com/rhasspy/piper/releases/download/2023.11.14-2/piper_windows_amd64.zip',archive)
with zipfile.ZipFile(archive) as z:
    for name in z.namelist():
        path = (r/'vendor/piper-runtime'/name).resolve()
        assert path.is_relative_to((r/'vendor/piper-runtime').resolve())
    z.extractall(r/'vendor/piper-runtime')
runtime = next((r/'vendor/piper-runtime').rglob('espeak-ng.dll')).parent
print('Phonemizer runtime',runtime,flush=True)
for dll in runtime.glob('*.dll'):
    # Keep the installed ORT 1.23.2; the archive contains an older ORT.
    if not dll.name.lower().startswith('onnxruntime'):shutil.copy2(dll,r/'target/release'/dll.name)
data = next((r/'vendor/piper-runtime').rglob('espeak-ng-data'))
shutil.copytree(data,r/'target/release/espeak-ng-data',dirs_exist_ok=True)
with urllib.request.urlopen('https://huggingface.co/api/models/rhasspy/piper-voices?blobs=true') as response:info=json.load(response)
revision=info['sha']
records=[]
for lang,rel in [('en','en/en_US/lessac/medium/en_US-lessac-medium'),('fr','fr/fr_FR/siwis/medium/fr_FR-siwis-medium')]:
    for suffix in ['.onnx','.onnx.json']:
        filename=rel+suffix
        source=pathlib.Path(hf_hub_download('rhasspy/piper-voices',filename,revision=revision))
        target=folder/(lang+suffix)
        shutil.copy2(source,target)
        expected=next(f for f in info['siblings'] if f['rfilename']==filename).get('lfs',{}).get('sha256')
        digest=hashlib.file_digest(target.open('rb'),'sha256').hexdigest()
        assert not expected or digest==expected
        records.append({'language':lang,'source':filename,'bytes':target.stat().st_size,'sha256':digest})
    card=pathlib.Path(hf_hub_download('rhasspy/piper-voices',str(pathlib.PurePosixPath(rel).parent/'MODEL_CARD'),revision=revision))
    shutil.copy2(card,folder/(lang+'-MODEL_CARD.txt'))
(folder/'manifest.json').write_text(json.dumps({'repository':'rhasspy/piper-voices','revision':revision,'runtime_release':'rhasspy/piper 2023.11.14-2','runtime_archive_sha256':hashlib.file_digest(archive.open('rb'),'sha256').hexdigest(),'artifacts':records},indent=2),encoding='utf8')
print('English and French offline voices installed',flush=True)
