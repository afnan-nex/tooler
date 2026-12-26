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

# 3. Restore Windows default 3/4-finger tap & 3-finger slide settings
$regNames = @(
    'ThreeFingerTapEnabled',
    'FourFingerTapEnabled',
    'ThreeFingerSlideEnabled',
    'ThreeFingerUp',
    'ThreeFingerDown',
    'ThreeFingerLeft',
    'ThreeFingerRight'
)
if (Test-Path $backupPath) {
    $backup = Get-Content -Path $backupPath -Raw -Encoding UTF8 | ConvertFrom-Json
    foreach ($name in $regNames) {
        $entry = $backup.PSObject.Properties[$name]
        if ($null -ne $entry -and $entry.Value.Existed) {
            Set-ItemProperty -Path $ptpKey -Name $name -Value ([int]$entry.Value.Value) -Type DWord -Force
        } else {
            Remove-ItemProperty -Path $ptpKey -Name $name -ErrorAction SilentlyContinue
        }
    }
    Remove-Item -Path $backupPath -Force
    Write-Host "Restored original Windows Precision TouchPad settings." -ForegroundColor Green
} else {
    foreach ($name in $regNames) {
        Remove-ItemProperty -Path $ptpKey -Name $name -ErrorAction SilentlyContinue
    }
    Write-Host "Cleared custom Precision TouchPad overrides (Windows defaults)." -ForegroundColor Yellow
}
