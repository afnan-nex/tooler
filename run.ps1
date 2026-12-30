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
$TempExe = Join-Path $env:TEMP $ExeName
$LatestYmlUrl = "https://raw.githubusercontent.com/afnan-nex/tooler/main/latest.yml?v=$(Get-Date -Format yyyyMMddHHmmss)"
$Url = "https://raw.githubusercontent.com/afnan-nex/tooler/main/rust-binary/$ExeName"

$TargetExe = $null

if ($LocalExe -and (Test-Path $LocalExe)) {
    Write-Host ">>> Launching local Tooler ($LocalExe)..." -ForegroundColor Green
    $TargetExe = $LocalExe
} else {
    # Always fetch the latest version URL from latest.yml when run via irm | iex
    try {
        $yml = Invoke-RestMethod -Uri $LatestYmlUrl -UseBasicParsing -TimeoutSec 15
        if ($yml -match "(?m)^version:\s*v?([0-9]+\.[0-9]+\.[0-9]+)") {
            Write-Host ">>> Latest version on GitHub: v$($Matches[1])" -ForegroundColor Cyan
        }
        if ($yml -match "(?m)^tooler_url:\s*(\S+)") {
            $Url = $Matches[1].Trim()
        }
    } catch {}

    # Stop any running instance so %TEMP%\tooler.exe can be overwritten cleanly
    Get-Process -Name "tooler" -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue

    $DownloadUrl = "$Url`?v=$(Get-Date -Format yyyyMMddHHmmss)"
    Write-Host ">>> Fetching latest Tooler ($ExeName)..." -ForegroundColor Cyan
    $downloaded = $false
    try {
        Invoke-WebRequest -Uri $DownloadUrl -OutFile $TempExe -UseBasicParsing -TimeoutSec 30
        if (Test-Path $TempExe) { $downloaded = $true }
    } catch {
        if (Get-Command curl.exe -ErrorAction SilentlyContinue) {
            Write-Host "Retrying download with curl..." -ForegroundColor Yellow
            Start-Process curl.exe -ArgumentList "-L", "-f", "-s", "-o `"$TempExe`"", $DownloadUrl -Wait -NoNewWindow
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
