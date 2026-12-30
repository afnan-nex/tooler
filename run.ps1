# ============================================================
#  Tooler - One-Liner Launcher (Rust Edition)
#  by AFNAN (https://github.com/afnan-nex/tooler)
#  Usage: irm https://raw.githubusercontent.com/afnan-nex/tooler/main/run.ps1 | iex
# ============================================================

try {
    [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12 -bor [Net.SecurityProtocolType]::Tls13
} catch {}

$ExeName = "tooler.exe"
$LocalExe = if ($PSScriptRoot) { Join-Path $PSScriptRoot "rust-binary\$ExeName" } else { $null }
$InstalledExe = Join-Path $env:LOCALAPPDATA "Tooler\$ExeName"
$TempExe = Join-Path $env:TEMP $ExeName
$Url = "https://raw.githubusercontent.com/afnan-nex/tooler/main/rust-binary/$ExeName"

$TargetExe = $null

if ($LocalExe -and (Test-Path $LocalExe)) {
    Write-Host ">>> Launching local Tooler ($LocalExe)..." -ForegroundColor Green
    $TargetExe = $LocalExe
} elseif (Test-Path $InstalledExe) {
    Write-Host ">>> Launching installed Tooler ($InstalledExe)..." -ForegroundColor Green
    $TargetExe = $InstalledExe
} else {
    Write-Host ">>> Fetching latest Tooler ($ExeName)..." -ForegroundColor Cyan
    $downloaded = $false
    try {
        Invoke-WebRequest -Uri ($Url + "?v=" + (Get-Random)) -OutFile $TempExe -UseBasicParsing -TimeoutSec 30
        if (Test-Path $TempExe) { $downloaded = $true }
    } catch {
        if (Get-Command curl.exe -ErrorAction SilentlyContinue) {
            Write-Host "Retrying download with curl..." -ForegroundColor Yellow
            Start-Process curl.exe -ArgumentList "-L", "-s", "-o `"$TempExe`"", $Url -Wait -NoNewWindow
            if (Test-Path $TempExe) { $downloaded = $true }
        }
    }

    if (-not $downloaded -or -not (Test-Path $TempExe)) {
        Write-Error "Failed to download $ExeName from $Url"
        return
    }
    $TargetExe = $TempExe
}

$LaunchArgs = @()
if ($Beta) { $LaunchArgs += "--beta" }

if ($LaunchArgs.Count -gt 0) {
    Start-Process -FilePath $TargetExe -ArgumentList $LaunchArgs
} else {
    Start-Process -FilePath $TargetExe
}
