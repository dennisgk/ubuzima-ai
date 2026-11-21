"""Install the verified multilingual Whisper Large v3 Turbo checkpoint."""
import hashlib
import json
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
REPO = "ggerganov/whisper.cpp"
REVISION = "5359861c739e955e79d9a303bcbc70fb988958b1"
SHA256 = "1fc70f774d38eb169993ac391eea357ef47c88757ef72ee5943879b7e8e2bc69"
SIZE = 1_624_555_275
target = ROOT / "model-cache/mobile/whisper-turbo.bin"
target.parent.mkdir(parents=True, exist_ok=True)


def verified(path):
    if not path.is_file() or path.stat().st_size != SIZE:
        return False
    with path.open("rb") as checkpoint:
        return hashlib.file_digest(checkpoint, "sha256").hexdigest() == SHA256


if not verified(target):
    pending = target.with_suffix(".download")
    url = f"https://huggingface.co/{REPO}/resolve/{REVISION}/ggml-large-v3-turbo.bin"
    urllib.request.urlretrieve(url, pending)
    if not verified(pending):
        raise RuntimeError("Whisper Turbo checkpoint failed size or SHA-256 verification")
    pending.replace(target)

target.with_suffix(".json").write_text(json.dumps({
    "model": "openai/whisper-large-v3-turbo",
    "distribution": REPO,
    "revision": REVISION,
    "sha256": SHA256,
    "bytes": SIZE,
}, indent=2), encoding="utf-8")
print(f"Whisper Large v3 Turbo installed and verified ({SIZE:,} bytes)")
