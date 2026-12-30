# ============================================================
#  Tooler - One-Liner Installer (Rust Edition)
#  by AFNAN (https://github.com/afnan-nex/tooler)
#  Usage: irm https://raw.githubusercontent.com/afnan-nex/tooler/main/install.ps1 | iex
# ============================================================

try {
    [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12 -bor [Net.SecurityProtocolType]::Tls13
} catch {}

$SetupName = "tooler-setup.exe"
$LocalSetup = if ($PSScriptRoot) { Join-Path $PSScriptRoot "rust-binary\$SetupName" } else { $null }
$TempSetup = Join-Path $env:TEMP $SetupName
$Url = "https://raw.githubusercontent.com/afnan-nex/tooler/main/rust-binary/$SetupName"

Write-Host ""
Write-Host "==========================================================" -ForegroundColor DarkCyan
Write-Host "           Launching Tooler Setup (Rust Edition)          " -ForegroundColor Cyan
Write-Host "==========================================================" -ForegroundColor DarkCyan
Write-Host ""

$TargetSetup = $null

if ($LocalSetup -and (Test-Path $LocalSetup)) {
    Write-Host ">>> Using local $SetupName..." -ForegroundColor Green
    $TargetSetup = $LocalSetup
} else {
    Write-Host ">>> Downloading $SetupName from repository..." -ForegroundColor Cyan
    $downloaded = $false
    try {
        Invoke-WebRequest -Uri ($Url + "?v=" + (Get-Random)) -OutFile $TempSetup -UseBasicParsing -TimeoutSec 30
        if (Test-Path $TempSetup) { $downloaded = $true }
    } catch {
        if (Get-Command curl.exe -ErrorAction SilentlyContinue) {
            Write-Host "Retrying download with curl..." -ForegroundColor Yellow
            Start-Process curl.exe -ArgumentList "-L", "-s", "-o `"$TempSetup`"", $Url -Wait -NoNewWindow
            if (Test-Path $TempSetup) { $downloaded = $true }
        }
    }

    if (-not $downloaded -or -not (Test-Path $TempSetup)) {
        Write-Error "Failed to download $SetupName from $Url"
        return
    }
    $TargetSetup = $TempSetup
}

if ($args.Count -gt 0) {
    & $TargetSetup @args
} else {
    & $TargetSetup
}
