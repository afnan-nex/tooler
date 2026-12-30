# ============================================================
#  Tooler - One-Liner Installer & Updater (Rust Edition)
#  by AFNAN (https://github.com/afnan-nex/tooler)
#  Usage: irm https://raw.githubusercontent.com/afnan-nex/tooler/main/install.ps1 | iex
# ============================================================

try {
    [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12 -bor [Net.SecurityProtocolType]::Tls13
} catch {}

$SetupName = "tooler-setup.exe"
$LocalSetup = if ($PSScriptRoot) { Join-Path $PSScriptRoot "rust-binary\$SetupName" } else { $null }
$TempSetup = Join-Path $env:TEMP $SetupName
$LatestYmlUrl = "https://raw.githubusercontent.com/afnan-nex/tooler/main/latest.yml?v=$(Get-Date -Format yyyyMMddHHmmss)"
$SetupUrl = "https://raw.githubusercontent.com/afnan-nex/tooler/main/rust-binary/$SetupName"

Write-Host ""
Write-Host "==========================================================" -ForegroundColor DarkCyan
Write-Host "        Tooler Setup & Updater (Rust Edition)             " -ForegroundColor Cyan
Write-Host "==========================================================" -ForegroundColor DarkCyan
Write-Host ""

# Stop running Tooler instances so binaries can be updated cleanly
Get-Process -Name "tooler" -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue

# Read latest.yml if online
$RemoteVer = $null
try {
    $yml = Invoke-RestMethod -Uri $LatestYmlUrl -UseBasicParsing -TimeoutSec 15
    if ($yml -match "(?m)^version:\s*v?([0-9]+\.[0-9]+\.[0-9]+)") {
        $RemoteVer = $Matches[1]
        Write-Host ">>> Latest version on GitHub: v$RemoteVer" -ForegroundColor Cyan
    }
    if ($yml -match "(?m)^setup_url:\s*(\S+)") {
        $SetupUrl = $Matches[1].Trim()
    }
} catch {
    Write-Host ">>> Could not fetch latest.yml (using fallback URL)." -ForegroundColor Yellow
}

$TargetSetup = $null
$IsRemoteInstall = $false

if ($LocalSetup -and (Test-Path $LocalSetup) -and (-not $args -or $args -notcontains "--remote")) {
    Write-Host ">>> Using local $SetupName..." -ForegroundColor Green
    $TargetSetup = $LocalSetup
} else {
    $IsRemoteInstall = $true
    $DownloadUrl = "$SetupUrl`?v=$(Get-Date -Format yyyyMMddHHmmss)"
    Write-Host ">>> Downloading latest $SetupName from GitHub..." -ForegroundColor Cyan
    $downloaded = $false
    try {
        Invoke-WebRequest -Uri $DownloadUrl -OutFile $TempSetup -UseBasicParsing -TimeoutSec 30
        if (Test-Path $TempSetup) { $downloaded = $true }
    } catch {
        if (Get-Command curl.exe -ErrorAction SilentlyContinue) {
            Write-Host "Retrying download with curl..." -ForegroundColor Yellow
            Start-Process curl.exe -ArgumentList "-L", "-f", "-s", "-o `"$TempSetup`"", $DownloadUrl -Wait -NoNewWindow
            if (Test-Path $TempSetup) { $downloaded = $true }
        }
    }

    if (-not $downloaded -or -not (Test-Path $TempSetup)) {
        Write-Error "Failed to download $SetupName from $SetupUrl"
        return
    }
    $TargetSetup = $TempSetup
}

$RunArgs = @()
if ($args.Count -gt 0) { $RunArgs += $args }
if ($IsRemoteInstall -and ($RunArgs -notcontains "--update")) {
    $RunArgs += "--update"
}

if ($RunArgs.Count -gt 0) {
    & $TargetSetup @RunArgs
} else {
    & $TargetSetup
}
