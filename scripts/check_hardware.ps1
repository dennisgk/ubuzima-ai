$ErrorActionPreference='Continue'
Set-Location (Split-Path $PSScriptRoot -Parent)
$hardware=[ordered]@{
 utc=(Get-Date).ToUniversalTime().ToString('o')
 cpu=(Get-CimInstance Win32_Processor).Name
 ram_bytes=(Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory
 disk_free_bytes=(Get-PSDrive C).Free
 gpu=(& nvidia-smi --query-gpu=name,memory.total,driver_version --format=csv,noheader)
 rust=(& rustc -V)
 cargo=(& cargo -V)
 cuda_toolkit=[bool](Get-Command nvcc -ErrorAction SilentlyContinue)
 cmake=[bool](Get-Command cmake -ErrorAction SilentlyContinue)
 administrator=([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
}
$hardware | ConvertTo-Json | Set-Content reports/hardware.json
$hardware | ConvertTo-Json
