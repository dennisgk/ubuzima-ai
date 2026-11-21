$ErrorActionPreference='Stop'
Set-Location (Split-Path $PSScriptRoot -Parent)
cargo fmt --all --check
if ($LASTEXITCODE) {throw 'Formatting failed'}
cargo clippy --workspace --all-targets -- -D warnings
if ($LASTEXITCODE) {throw 'Clippy failed'}
cargo test --workspace
if ($LASTEXITCODE) {throw 'Tests failed'}
& ./target/release/ubuzima-windows.exe --smoke
if ($LASTEXITCODE) {throw 'Native inference failed'}
