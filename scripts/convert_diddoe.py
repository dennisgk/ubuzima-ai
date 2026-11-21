"""Export the exact two source CNN architectures, with strict weights and parity."""
import hashlib
import importlib
import json
import pathlib
import numpy as np
import onnxruntime as ort
import torch
from cache_budget import ensure_capacity

root = pathlib.Path(__file__).resolve().parents[1]
ensure_capacity(50_000_000)
torch.set_num_threads(4)
repo = 'diddoe/skin-lesion-classifiers'
reports = []
for version in (1, 2):
    module = importlib.import_module(f'diddoe_cnn_v{version}')
    model = module.SkinLesionCNN(num_classes=14)
    checkpoint = f'custom_cnn_v{version}/v{version}_custom_cnn_skin_lesion_100_epochs.pth'
    state = torch.load(root / 'model-cache/original/diddoe--skin-lesion-classifiers' / checkpoint, map_location='cpu', weights_only=True)
    model.load_state_dict(state, strict=True)
    model.eval()
    target = root / f'model-cache/mobile/diddoe-v{version}.onnx'
    torch.onnx.export(model, torch.zeros(1, 3, 224, 224), str(target), input_names=['pixel_values'], output_names=['logits'], opset_version=17, dynamo=False)
    options = ort.SessionOptions()
    options.intra_op_num_threads = 4
    session = ort.InferenceSession(str(target), sess_options=options, providers=['CPUExecutionProvider'])
    errors = []
    for seed in range(3):
        torch.manual_seed(seed)
        tensor = torch.randn(1, 3, 224, 224)
        with torch.inference_mode():
            reference = model(tensor).numpy()
        actual = session.run(None, {'pixel_values': tensor.numpy()})[0]
        errors.append(float(np.max(np.abs(reference - actual))))
    assert max(errors) < 1e-4, errors
    metadata = {'repo': repo, 'selected_checkpoint': checkpoint, 'labels': json.loads((root / f'scripts/diddoe_labels_v{version}.json').read_text()), 'input_size': 224, 'resize_short': 256, 'center_crop': 224, 'mean': [.485, .456, .406], 'std': [.229, .224, .225], 'preprocessing_version': 'rgb-short256-center224-bilinear-imagenet-v1', 'normalization': 'softmax', 'sha256': hashlib.file_digest(target.open('rb'), 'sha256').hexdigest(), 'source_code_revision': 'faef00b934ee993be707b40f0cf0021420deedcc', 'max_logit_error': max(errors), 'parity_inputs': '3 seeded normalized tensors; image preprocessing and clinical validation separate'}
    target.with_suffix('.json').write_text(json.dumps(metadata, indent=2), encoding='utf8')
    reports.append({'status': 'passed source-to-ONNX tensor parity', **metadata})
    print(checkpoint, max(errors), flush=True)
    del session, model
(root / 'reports/diddoe_conversion_parity.json').write_text(json.dumps(reports, indent=2), encoding='utf8')
