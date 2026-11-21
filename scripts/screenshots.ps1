param([string]$Configuration='debug')
$ErrorActionPreference='Stop'
Set-Location (Split-Path $PSScriptRoot -Parent)
$exe=(Resolve-Path "target/$Configuration/ubuzima-windows.exe").Path
New-Item -ItemType Directory -Force reports/screenshots | Out-Null
$cases=@(
 @{name='ai';screen='ai'},@{name='ai-menu';screen='menu'},@{name='ai-chat';screen='chat'},@{name='ai-history';screen='drawer'},
 @{name='chw-demo';screen='chw'},@{name='data';screen='data'},@{name='forms';screen='forms'},@{name='images';screen='images'},
 @{name='form-onset';screen='form'},@{name='form-severity-zero';screen='severity';scroll='2300'},@{name='form-last';screen='last';scroll='10000'},@{name='form-review';screen='review'},
 @{name='profile-en';screen='profile'},@{name='profile-fr';screen='profile';lang='fr'},@{name='profile-rw';screen='profile';lang='rw'},
 @{name='form-fr';screen='form';lang='fr'},@{name='form-rw';screen='form';lang='rw'},@{name='error';screen='error'},
 @{name='width-320';screen='data';width='320'},@{name='width-375';screen='data';width='375'},@{name='width-430';screen='data';width='430'},
 @{name='keyboard-safe-area';screen='chat';keyboard=$true}
)
foreach($case in $cases){
 $capture="reports/screenshots/$($case.name).png"
 $data="reports/private/screenshots-$($case.name)-$([DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds())"
 $appArgs=@('--screen',$case.screen,'--capture',$capture,'--data',$data)
 if($case.lang){$appArgs+=@('--language',$case.lang)}
 if($case.width){$appArgs+=@('--width',$case.width)}
 if($case.scroll){$appArgs+=@('--scroll',$case.scroll)}
 if($case.keyboard){$appArgs+=@('--keyboard','--safe-area')}
 & $exe @appArgs
 if($LASTEXITCODE -ne 0 -or !(Test-Path $capture)){throw "Screenshot failed: $($case.name)"}
 Write-Host "Captured $($case.name)"
}
