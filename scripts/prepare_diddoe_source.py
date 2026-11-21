"""Extract reviewed architecture classes, never execute training notebook cells."""
import ast
import json
import pathlib
import subprocess

root = pathlib.Path(__file__).resolve().parents[1]
source = root / 'vendor/diddoe-src'
revision = 'faef00b934ee993be707b40f0cf0021420deedcc'
assert subprocess.check_output(['git', '-C', str(source), 'rev-parse', 'HEAD'], text=True).strip() == revision
names = {'SqueezeExcitation', 'SkinLesionConvBlock', 'ResidualSkinBlock', 'MultiScaleFeatureBlock', 'MultiHeadSelfAttention', 'SkinLesionCNN'}
for version, notebook in [(1, 'custom_cnn_v1/custom-cnn-skin-lesion.ipynb'), (2, 'custom_cnn_v2/custom_cnn_v2.ipynb')]:
    data = json.loads((source / notebook).read_text(encoding='utf8'))
    classes = {}
    labels = None
    for cell in data['cells']:
        if cell['cell_type'] != 'code':
            continue
        try:
            tree = ast.parse(''.join(cell['source']))
        except SyntaxError:
            continue
        for node in tree.body:
            if isinstance(node, ast.ClassDef) and node.name in names:
                assert node.name not in classes
                classes[node.name] = ast.unparse(node)
        for output in cell.get('outputs', []):
            for line in ''.join(output.get('text', [])).splitlines():
                if line.startswith('Classes: '):
                    labels = ast.literal_eval(line[len('Classes: '):])
    assert set(classes) == names and labels is not None and len(labels) == 14
    header = f'# Copyright (c) 2025-2026 Jay Hu; MIT, see licenses/diddoe-MIT.txt.\n# Source {revision}, {notebook}; extracted without executing notebook.\nimport torch\nfrom torch import nn\n\n'
    (root / f'scripts/diddoe_cnn_v{version}.py').write_text(header + '\n\n'.join(classes.values()) + '\n', encoding='utf8')
    (root / f'scripts/diddoe_labels_v{version}.json').write_text(json.dumps(labels, indent=2), encoding='utf8')
(root / 'licenses').mkdir(exist_ok=True)
(root / 'licenses/diddoe-MIT.txt').write_bytes((source / 'LICENSE').read_bytes())
