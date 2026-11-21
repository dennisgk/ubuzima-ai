param([switch]$SkipModels)
$ErrorActionPreference='Stop'
Set-Location (Split-Path $PSScriptRoot -Parent)
if (!(Test-Path .gitignore)) { throw 'Secret protection .gitignore is required' }
New-Item -ItemType Directory -Force reports | Out-Null
$hardware = [ordered]@{
 time=(Get-Date).ToUniversalTime().ToString('o')
 cpu=(Get-CimInstance Win32_Processor).Name
 ram_bytes=(Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory
 disk_free_bytes=(Get-PSDrive C).Free
 rust=(& rustc -V)
 cargo=(& cargo -V)
 cuda_toolkit= [bool](Get-Command nvcc -ErrorAction SilentlyContinue)
 cmake= [bool](Get-Command cmake -ErrorAction SilentlyContinue)
 gpu=(& nvidia-smi --query-gpu=name,memory.total,driver_version --format=csv,noheader)
}
$hardware | ConvertTo-Json | Set-Content reports/hardware.json
python -m pip install -r scripts/requirements-conversion.txt
if ($LASTEXITCODE) {throw 'Converter dependency installation failed'}
if (!(Test-Path vendor/llama.cpp)) {
 git clone https://github.com/ggml-org/llama.cpp vendor/llama.cpp
 git -C vendor/llama.cpp checkout 29b52d398b294509746ec0a3f28948a3107c0213
}
if (!$SkipModels) {python scripts/download_all.py}
python scripts/convert_all.py
if ($LASTEXITCODE) {throw "A native conversion failed; inspect reports/conversion_attempts.json"}
if (!(Test-Path vendor/whisper.cpp)) {
 git clone https://github.com/ggml-org/whisper.cpp vendor/whisper.cpp
 git -C vendor/whisper.cpp checkout 5eaee0cc9024eb9e9a99469199920c8b7f5cb9ec
}
if (!(Test-Path vendor/openai-whisper)) {
 git clone https://github.com/openai/whisper vendor/openai-whisper
 git -C vendor/openai-whisper checkout 86098128c0b4f24f0e2aa2994de830614b474227
}
python -m pip install ninja==1.13.0
python scripts/setup_cuda.py
if ($LASTEXITCODE) {throw 'CUDA toolchain setup failed'}
python scripts/configure_gpu.py
python scripts/setup_speech.py
if ($LASTEXITCODE) {throw 'Native Whisper CUDA setup failed'}
python scripts/setup_whisper_turbo.py
if ($LASTEXITCODE) {throw 'Whisper Large v3 Turbo installation failed'}
python scripts/setup_piper.py
if ($LASTEXITCODE) {throw 'Offline EN/FR voice setup failed'}
python scripts/setup_gpu_onnx.py
if ($LASTEXITCODE) {throw 'DirectML ONNX Runtime setup failed'}
$env:LIBCLANG_PATH=python -c "import clang,pathlib;print(pathlib.Path(clang.__file__).parent/'native')"
cargo build --locked --release -p ubuzima-windows --features ubuzima-app/llama
if ($LASTEXITCODE) {throw 'Rust release build failed'}
python scripts/models.py smoke_all
if ($LASTEXITCODE) {throw 'Native smoke test failed'}
python scripts/finalize_reports.py --refresh-manifest
python scripts/create_mobile_manifest.py
Write-Host 'Launch: scripts/launch_windows.ps1'
