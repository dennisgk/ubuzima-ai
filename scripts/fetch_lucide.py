"""Fetch a small pinned subset of original Lucide SVGs and retain their license."""
import json
import pathlib
import urllib.request

root = pathlib.Path(__file__).resolve().parents[1]
headers = {'User-Agent': 'UbuzimaAI-assets'}
def get(url):
    with urllib.request.urlopen(urllib.request.Request(url, headers=headers), timeout=45) as response:
        return response.read()
commit = json.loads(get('https://api.github.com/repos/lucide-icons/lucide/commits/main'))['sha']
names = ['copy', 'volume-2', 'languages', 'image-plus', 'mic', 'send-horizontal', 'square', 'x', 'share-2', 'pencil', 'trash', 'download', 'rotate-ccw', 'eye', 'plus', 'arrow-left', 'menu', 'play', 'clipboard-list', 'messages-square', 'folder', 'check', 'chevron-right', 'ellipsis']
folder = root / 'assets/icons/lucide'
folder.mkdir(parents=True, exist_ok=True)
for name in names:
    data = get(f'https://raw.githubusercontent.com/lucide-icons/lucide/{commit}/icons/{name}.svg')
    assert b'<svg' in data and b'<script' not in data
    (folder / f'{name}.svg').write_bytes(data)
(root / 'licenses').mkdir(exist_ok=True)
(root / 'licenses/lucide-ISC.txt').write_bytes(get(f'https://raw.githubusercontent.com/lucide-icons/lucide/{commit}/LICENSE'))
(folder / 'source.json').write_text(json.dumps({'source': 'https://github.com/lucide-icons/lucide', 'revision': commit, 'icons': names}, indent=2), encoding='utf8')
print('Fetched', len(names), 'Lucide icons at', commit)
