"""Exact source Keras architecture + full H5 weights, using the Torch backend.

Keras export documentation: https://keras.io/api/models/model_saving_apis/export/
No TensorFlow backend or cross-backend parity is claimed by this conversion.
"""
import os
os.environ['KERAS_BACKEND'] = 'torch'
import hashlib
import json
import pathlib
import keras
import numpy as np
import onnxruntime as ort
import torch
from cache_budget import ensure_capacity

root = pathlib.Path(__file__).resolve().parents[1]
ensure_capacity(20_000_000)
torch.set_num_threads(4)
folder = root / 'model-cache/original/Radubotchway--dermaid-skin-condition-classifier'
base = keras.applications.MobileNetV2(input_shape=(128, 128, 3), include_top=False, weights=None)
base.trainable = False
model = keras.Sequential([base, keras.layers.GlobalAveragePooling2D(), keras.layers.Dense(128, activation='relu'), keras.layers.Dense(9, activation='softmax')])
model(np.zeros((1, 128, 128, 3), dtype='float32'), training=False)
model.load_weights(folder / 'model.weights.h5', skip_mismatch=False)

class Nchw(torch.nn.Module):
    def __init__(self):
        super().__init__()
        self.model = model
    def forward(self, pixels):
        return self.model(pixels.permute(0, 2, 3, 1), training=False)

wrapper = Nchw().eval()
target = root / 'model-cache/mobile/dermaid.onnx'
torch.onnx.export(wrapper, torch.zeros(1, 3, 128, 128), str(target), input_names=['pixel_values'], output_names=['probabilities'], opset_version=17, dynamo=False)
options = ort.SessionOptions()
options.intra_op_num_threads = 4
session = ort.InferenceSession(str(target), sess_options=options, providers=['CPUExecutionProvider'])
errors = []
for seed in range(5):
    torch.manual_seed(seed)
    tensor = torch.rand(1, 3, 128, 128)
    with torch.inference_mode():
        reference = wrapper(tensor).numpy()
    actual = session.run(None, {'pixel_values': tensor.numpy()})[0]
    errors.append(float(np.max(np.abs(reference - actual))))
assert max(errors) < 1e-4, errors
labels = folder.joinpath('class_names.txt').read_text().splitlines()
assert len(labels) == 9
metadata = {'repo': 'Radubotchway/dermaid-skin-condition-classifier', 'labels': labels, 'canonical_labels': ['cellulitis', 'impetigo', 'clear_skin', 'athletes_foot', 'nail_fungus', 'ringworm', 'cutaneous_larva_migrans', 'chicken_pox', 'shingles'], 'input_size': 128, 'interpolation': 'nearest', 'mean': [0., 0., 0.], 'std': [1., 1., 1.], 'normalization': 'native_probabilities', 'preprocessing_version': 'rgb-resize128-nearest-div255-v1', 'sha256': hashlib.file_digest(target.open('rb'), 'sha256').hexdigest(), 'max_probability_error': max(errors), 'reference_backend': 'Keras 3.15.1 Torch; strict full H5 load; TensorFlow cross-backend validation pending', 'parity_inputs': '5 seeded synthetic input tensors; not clinical validation'}
target.with_suffix('.json').write_text(json.dumps(metadata, indent=2), encoding='utf8')
(root / 'reports/dermaid_conversion_parity.json').write_text(json.dumps(metadata, indent=2), encoding='utf8')
print(json.dumps(metadata), flush=True)
