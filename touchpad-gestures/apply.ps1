param(
    [switch]$RestartExplorer
)

$ErrorActionPreference = 'Stop'

$dir = Split-Path -Parent $MyInvocation.MyCommand.Path
$exe = Join-Path $dir 'TouchpadGestures.exe'
$backupPath = Join-Path $dir 'ptp-backup.json'
$startupDir = [Environment]::GetFolderPath('Startup')
$shortcutPath = Join-Path $startupDir 'Tooler Touchpad Gestures.lnk'
$ptpKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\PrecisionTouchPad'

if (-not (Test-Path $exe)) {
    & (Join-Path $dir 'build.ps1')
}

# 1. One-time backup of Windows built-in 3- and 4-finger tap settings
if (-not (Test-Path $backupPath)) {
    $p3 = Get-ItemProperty -Path $ptpKey -Name 'ThreeFingerTapEnabled' -ErrorAction SilentlyContinue
    $p4 = Get-ItemProperty -Path $ptpKey -Name 'FourFingerTapEnabled' -ErrorAction SilentlyContinue
    $backup = @{
        ThreeExisted = ($null -ne $p3)
        ThreeValue   = if ($null -ne $p3) { [int]$p3.ThreeFingerTapEnabled } else { $null }
        FourExisted  = ($null -ne $p4)
        FourValue    = if ($null -ne $p4) { [int]$p4.FourFingerTapEnabled } else { $null }
    }
    $backup | ConvertTo-Json | Out-File -FilePath $backupPath -Encoding UTF8
}

# 2. Disable Windows built-in 3-finger (Search) & 4-finger (Notification Center) taps
if (-not (Test-Path $ptpKey)) {
    New-Item -Path $ptpKey -Force | Out-Null
}
Set-ItemProperty -Path $ptpKey -Name 'ThreeFingerTapEnabled' -Value 0 -Type DWord -Force
Set-ItemProperty -Path $ptpKey -Name 'FourFingerTapEnabled' -Value 0 -Type DWord -Force
Write-Host "Disabled Windows default 3- and 4-finger taps." -ForegroundColor Green

# 3. Stop existing instance and launch hidden in background
Get-Process -Name 'TouchpadGestures' -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
Start-Sleep -Milliseconds 200
Start-Process -FilePath $exe -WindowStyle Hidden
Write-Host "Started TouchpadGestures.exe silently in the background." -ForegroundColor Green

# 4. Add Startup shortcut so it runs on login
$wsh = New-Object -ComObject WScript.Shell
$sc = $wsh.CreateShortcut($shortcutPath)
$sc.TargetPath = $exe
$sc.WorkingDirectory = $dir
$sc.WindowStyle = 7  # Minimized/hidden
$sc.Description = 'Tooler Touchpad Gestures (3F tap=Copy, 4F tap=Paste, 3F hold=Select All)'
$sc.Save()
Write-Host "Added Startup shortcut: $shortcutPath" -ForegroundColor Green
if ($RestartExplorer) {
    Write-Host "Restarting explorer.exe to apply touchpad tap changes immediately..." -ForegroundColor Yellow
    Stop-Process -Name explorer -Force -ErrorAction SilentlyContinue
} else {
    Write-Host "Note: Restart explorer.exe (or run .\apply.ps1 -RestartExplorer, or sign out/in) so Windows reloads ThreeFingerTapEnabled/FourFingerTapEnabled." -ForegroundColor Yellow
}
