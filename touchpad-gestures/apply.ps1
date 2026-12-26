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

# 1. One-time backup of Windows default 3/4-finger tap & 3-finger slide settings
$regNames = @(
    'ThreeFingerTapEnabled',
    'FourFingerTapEnabled',
    'ThreeFingerSlideEnabled',
    'ThreeFingerUp',
    'ThreeFingerDown',
    'ThreeFingerLeft',
    'ThreeFingerRight'
)
if (-not (Test-Path $backupPath)) {
    $backup = @{}
    foreach ($name in $regNames) {
        $prop = Get-ItemProperty -Path $ptpKey -Name $name -ErrorAction SilentlyContinue
        $backup[$name] = @{
            Existed = ($null -ne $prop)
            Value   = if ($null -ne $prop) { [int]$prop.$name } else { $null }
        }
    }
    $backup | ConvertTo-Json -Depth 4 | Out-File -FilePath $backupPath -Encoding UTF8
}

# 2. Configure Windows Precision TouchPad:
#    - Disable default 3/4-finger taps (Search / Notifications)
#    - Set 3-finger slide to Custom (65535): Up/Down = Nothing (0, handled by daemon), Left/Right = Switch apps (1, native Alt+Tab)
if (-not (Test-Path $ptpKey)) {
    New-Item -Path $ptpKey -Force | Out-Null
}
Set-ItemProperty -Path $ptpKey -Name 'ThreeFingerTapEnabled' -Value 0 -Type DWord -Force
Set-ItemProperty -Path $ptpKey -Name 'FourFingerTapEnabled' -Value 0 -Type DWord -Force
Set-ItemProperty -Path $ptpKey -Name 'ThreeFingerSlideEnabled' -Value 65535 -Type DWord -Force
Set-ItemProperty -Path $ptpKey -Name 'ThreeFingerUp' -Value 0 -Type DWord -Force
Set-ItemProperty -Path $ptpKey -Name 'ThreeFingerDown' -Value 0 -Type DWord -Force
Set-ItemProperty -Path $ptpKey -Name 'ThreeFingerLeft' -Value 1 -Type DWord -Force
Set-ItemProperty -Path $ptpKey -Name 'ThreeFingerRight' -Value 1 -Type DWord -Force
Write-Host "Configured Precision TouchPad (custom 3F slide: Up/Down=daemon, L/R=1 Switch apps)." -ForegroundColor Green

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
