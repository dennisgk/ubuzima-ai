"""Generate local Cargo build configuration for this Windows CUDA installation."""
import pathlib
r=pathlib.Path(__file__).resolve().parents[1]
(r/'.cargo').mkdir(exist_ok=True)
(r/'.cargo/config.toml').write_text('''# Portable toolchain installed by scripts/setup_cuda.py.
[build]
jobs = 4
[env]
CUDA_PATH = { value = "vendor/cuda", relative = true }
CUDACXX = { value = "vendor/cuda/bin/nvcc.exe", relative = true }
CMAKE_CUDA_COMPILER = { value = "vendor/cuda/bin/nvcc.exe", relative = true }
LIBCLANG_PATH = { value = "vendor/clang-runtime", relative = true }
CMAKE_GENERATOR = "Ninja"
CUDAARCHS = "89"
CMAKE_CUDA_ARCHITECTURES = "89"
CMAKE_BUILD_PARALLEL_LEVEL = "4"
''',encoding='utf8')
