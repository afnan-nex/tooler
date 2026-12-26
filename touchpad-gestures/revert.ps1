$ErrorActionPreference = 'Stop'

$dir = Split-Path -Parent $MyInvocation.MyCommand.Path
$backupPath = Join-Path $dir 'ptp-backup.json'
$startupDir = [Environment]::GetFolderPath('Startup')
$shortcutPath = Join-Path $startupDir 'Tooler Touchpad Gestures.lnk'
$ptpKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\PrecisionTouchPad'

# 1. Stop running daemon
Get-Process -Name 'TouchpadGestures' -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
Write-Host "Stopped TouchpadGestures.exe." -ForegroundColor Green

# 2. Remove Startup shortcut
if (Test-Path $shortcutPath) {
    Remove-Item -Path $shortcutPath -Force
    Write-Host "Removed Startup shortcut." -ForegroundColor Green
}

# 3. Restore Windows built-in 3- and 4-finger tap settings
if (Test-Path $backupPath) {
    $backup = Get-Content -Path $backupPath -Raw -Encoding UTF8 | ConvertFrom-Json
    if ($backup.ThreeExisted) {
        Set-ItemProperty -Path $ptpKey -Name 'ThreeFingerTapEnabled' -Value ([int]$backup.ThreeValue) -Type DWord -Force
    } else {
        Remove-ItemProperty -Path $ptpKey -Name 'ThreeFingerTapEnabled' -ErrorAction SilentlyContinue
    }
    if ($backup.FourExisted) {
        Set-ItemProperty -Path $ptpKey -Name 'FourFingerTapEnabled' -Value ([int]$backup.FourValue) -Type DWord -Force
    } else {
        Remove-ItemProperty -Path $ptpKey -Name 'FourFingerTapEnabled' -ErrorAction SilentlyContinue
    }
    Remove-Item -Path $backupPath -Force
    Write-Host "Restored original Windows 3- and 4-finger tap settings." -ForegroundColor Green
} else {
    Remove-ItemProperty -Path $ptpKey -Name 'ThreeFingerTapEnabled' -ErrorAction SilentlyContinue
    Remove-ItemProperty -Path $ptpKey -Name 'FourFingerTapEnabled' -ErrorAction SilentlyContinue
    Write-Host "Cleared custom 3- and 4-finger tap overrides (Windows defaults)." -ForegroundColor Yellow
}
