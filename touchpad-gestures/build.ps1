$ErrorActionPreference = 'Stop'

$dir = Split-Path -Parent $MyInvocation.MyCommand.Path
$src = Join-Path $dir 'TouchpadGestures.cs'
$out = Join-Path $dir 'TouchpadGestures.exe'

$cscCandidates = @(
    "$env:WINDIR\Microsoft.NET\Framework64\v4.0.30319\csc.exe",
    "$env:WINDIR\Microsoft.NET\Framework\v4.0.30319\csc.exe"
)
$csc = $cscCandidates | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $csc) {
    throw "Could not find .NET Framework csc.exe compiler."
}

# Stop running instance before overwriting executable
Get-Process -Name 'TouchpadGestures' -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
Start-Sleep -Milliseconds 200

Write-Host "Compiling TouchpadGestures.cs -> TouchpadGestures.exe..." -ForegroundColor Cyan
& $csc /nologo /optimize+ /platform:anycpu /target:winexe /out:"$out" "$src"
if ($LASTEXITCODE -ne 0) {
    throw "Compilation failed with exit code $LASTEXITCODE"
}

Write-Host "Build succeeded: $out" -ForegroundColor Green
