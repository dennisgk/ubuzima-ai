param([string]$DataPath='')
Set-Location (Split-Path $PSScriptRoot -Parent)
if ($DataPath) { & ./target/release/ubuzima-windows.exe --data $DataPath }
else { & ./target/release/ubuzima-windows.exe }
