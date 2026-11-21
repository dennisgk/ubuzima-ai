param([string]$Configuration='release')
$ErrorActionPreference='Stop'
Set-Location (Split-Path $PSScriptRoot -Parent)
$exe=(Resolve-Path "target/$Configuration/ubuzima-windows.exe").Path
$rows=@()
$before=@{}
Get-ChildItem reports/private/tts-*.wav -ErrorAction SilentlyContinue | ForEach-Object {$before[$_.Name]=(Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash}
foreach($flag in @('--smoke','--pressure-smoke','--translation-smoke','--tts-smoke','--qwen-smoke')){
 $name=$flag.TrimStart('-')
 $gpuBefore=(& nvidia-smi --query-gpu=memory.used --format=csv,noheader,nounits)
 $timer=[Diagnostics.Stopwatch]::StartNew()
 $process=New-Object System.Diagnostics.Process
 $process.StartInfo.FileName=$exe
 $process.StartInfo.Arguments=$flag
 $process.StartInfo.UseShellExecute=$false
 $process.StartInfo.CreateNoWindow=$true
 $process.StartInfo.RedirectStandardOutput=$true
 $process.StartInfo.RedirectStandardError=$true
 $null=$process.Start()
 $stdoutTask=$process.StandardOutput.ReadToEndAsync()
 $stderrTask=$process.StandardError.ReadToEndAsync()
 $peak=0L;$samples=0
 while(!$process.HasExited){$process.Refresh();$peak=[Math]::Max($peak,$process.PeakWorkingSet64);$samples++;Start-Sleep -Milliseconds 200}
 $process.WaitForExit();$timer.Stop()
 [IO.File]::WriteAllText((Join-Path (Get-Location) "reports/$name.stdout.log"),$stdoutTask.GetAwaiter().GetResult())
 [IO.File]::WriteAllText((Join-Path (Get-Location) "reports/$name.stderr.log"),$stderrTask.GetAwaiter().GetResult())
 $gpuAfter=(& nvidia-smi --query-gpu=memory.used --format=csv,noheader,nounits)
 $row=[ordered]@{test=$flag;exit_code=$process.ExitCode;wall_seconds=$timer.Elapsed.TotalSeconds;peak_process_working_set_bytes=$peak;samples=$samples;gpu_total_before_mib=$gpuBefore;gpu_total_after_mib=$gpuAfter;model_backend='CPU only; no CUDA provider or GPU offload layers';model_peak_vram_bytes=$null}
 $rows+=$row
 $rows | ConvertTo-Json -Depth 5 | Set-Content -Encoding utf8 reports/windows_benchmark_samples.json
 Write-Host "$flag completed: $($row.wall_seconds) s, peak RAM $peak bytes, exit $($process.ExitCode)"
 if($process.ExitCode -ne 0){throw "Native test failed: $flag"}
}
$repro=@()
Get-ChildItem reports/private/tts-*.wav | ForEach-Object {$hash=(Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash;$repro+=@{file=$_.Name;identical_to_prior_run=($before[$_.Name] -eq $hash);sha256=$hash}}
$repro | ConvertTo-Json | Set-Content -Encoding utf8 reports/tts_reproducibility.json
