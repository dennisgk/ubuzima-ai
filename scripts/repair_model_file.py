"""Replace one hash-invalid original checkpoint with its pinned upstream file."""
import argparse
import hashlib
import json
import os
import pathlib
import shutil
os.environ.setdefault('HF_HUB_DISABLE_XET', '1')
os.environ['HF_HUB_DISABLE_TELEMETRY'] = '1'
from huggingface_hub import hf_hub_download

parser = argparse.ArgumentParser()
parser.add_argument('--repo', required=True)
parser.add_argument('--file', required=True)
args = parser.parse_args()
root = pathlib.Path(__file__).resolve().parents[1]
manifest = root / 'model-manifests/models.json'
models = json.loads(manifest.read_text())
model = next(m for m in models if m['id'] == args.repo)
item = next(f for f in model['files'] if f['path'] == args.file)
folder = root / 'model-cache/original' / args.repo.replace('/', '--')
path = (folder / args.file).resolve()
assert path.is_relative_to((root / 'model-cache/original').resolve())
expected = item['sha256']
assert expected, 'Refuse repair without a pinned upstream SHA256'
if path.exists():
    digest = hashlib.file_digest(path.open('rb'), 'sha256').hexdigest()
    if digest == expected:
        print('Existing file already matches pinned SHA256', flush=True)
    else:
        print('Removing only hash-invalid checkpoint before replacement:', args.file, flush=True)
        path.unlink()
if not path.exists():
    assert shutil.disk_usage(root).free - item['bytes'] >= 18 * 1024**3, 'Retain 18 GiB filesystem reserve'
    token_path = root / 'ubuzima-ai-docs/huggingface.txt'
    if not token_path.exists():
        token_path = root.parent / 'ubuzima-ai-docs/huggingface.txt'
    token = token_path.read_text().strip() if token_path.exists() else None
    hf_hub_download(repo_id=args.repo, filename=args.file, revision=model['revision'], local_dir=folder, token=token, force_download=True)
digest = hashlib.file_digest(path.open('rb'), 'sha256').hexdigest()
assert digest == expected, 'Replacement SHA256 mismatch'
item.update(downloaded=True, actual_bytes=path.stat().st_size, actual_sha256=digest)
item.pop('error', None)
model['status'] = 'source downloaded; conversion needed' if all(f.get('downloaded') or f.get('excluded') for f in model['files']) else 'partial / blocked'
temporary = manifest.with_suffix('.json.tmp')
temporary.write_text(json.dumps(models, indent=2), encoding='utf8')
temporary.replace(manifest)
print('Pinned checkpoint repair verified:', args.file, flush=True)
