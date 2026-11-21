"""Combined original/native/partial model-cache budget; decimal GB, separate from build output."""
import os,pathlib
ROOT=pathlib.Path(__file__).resolve().parents[1]
MAX_BYTES=int(os.environ['UBUZIMA_CACHE_MAX_BYTES']) if os.environ.get('UBUZIMA_CACHE_MAX_BYTES') else None
def used_bytes():return sum(p.stat().st_size for p in (ROOT/'model-cache').rglob('*') if p.is_file())
def ensure_capacity(additional_bytes):
 used=used_bytes()
 if MAX_BYTES is not None and used+additional_bytes>MAX_BYTES:raise RuntimeError(f'Model cache budget: {used} bytes used + {additional_bytes} additional bytes exceeds {MAX_BYTES} bytes. Existing models were preserved.')
 return used
if __name__=='__main__':print(f'{used_bytes()/1e9:.2f} GB used; '+(f'{MAX_BYTES/1e9:.2f} GB configured limit' if MAX_BYTES else 'no fixed model-cache limit'))
