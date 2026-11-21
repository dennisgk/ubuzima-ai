"""Vendor Inter at a pinned Google Fonts source revision; app never downloads fonts."""
import json
import pathlib
import urllib.request

root = pathlib.Path(__file__).resolve().parents[1]
def get(url):
    with urllib.request.urlopen(urllib.request.Request(url, headers={'User-Agent':'UbuzimaAI-assets'}), timeout=45) as response:
        return response.read()
revision = json.loads(get('https://api.github.com/repos/google/fonts/commits?path=ofl/inter&per_page=1'))[0]['sha']
base = f'https://raw.githubusercontent.com/google/fonts/{revision}/ofl/inter/'
folder = root / 'assets/fonts'
folder.mkdir(parents=True, exist_ok=True)
(folder / 'Inter.ttf').write_bytes(get(base + 'Inter%5Bopsz,wght%5D.ttf'))
(root / 'licenses/Inter-OFL.txt').write_bytes(get(base + 'OFL.txt'))
(folder / 'source.json').write_text(json.dumps({'source':'https://github.com/google/fonts/tree/main/ofl/inter','revision':revision,'family':'Inter'}, indent=2),encoding='utf8')
print('Vendored Inter', revision)
