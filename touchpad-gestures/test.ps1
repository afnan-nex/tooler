$ErrorActionPreference = 'Stop'

$dir = Split-Path -Parent $MyInvocation.MyCommand.Path
$exe = Join-Path $dir 'TouchpadGestures.exe'
$ptpKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\PrecisionTouchPad'

if (-not (Test-Path $exe)) {
    & (Join-Path $dir 'build.ps1')
}

# Stop any background instance so our debug instance owns the mutex
Get-Process -Name 'TouchpadGestures' -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
Start-Sleep -Milliseconds 200

# Temporarily disable Windows built-in 3/4-finger taps during test (restored on exit)
$orig3 = Get-ItemProperty -Path $ptpKey -Name 'ThreeFingerTapEnabled' -ErrorAction SilentlyContinue
$orig4 = Get-ItemProperty -Path $ptpKey -Name 'FourFingerTapEnabled' -ErrorAction SilentlyContinue

try {
    if (Test-Path $ptpKey) {
        Set-ItemProperty -Path $ptpKey -Name 'ThreeFingerTapEnabled' -Value 0 -Type DWord -Force
        Set-ItemProperty -Path $ptpKey -Name 'FourFingerTapEnabled' -Value 0 -Type DWord -Force
        Write-Host "Set registry ThreeFingerTapEnabled=0 and FourFingerTapEnabled=0 for testing." -ForegroundColor Yellow
        Write-Host "Note: Windows caches these in explorer.exe. To stop Search/Notifications immediately, restart explorer.exe (taskkill /f /im explorer.exe; start explorer.exe) or sign out/in." -ForegroundColor DarkYellow
    }

    & $exe --debug @args
} finally {
    if (Test-Path $ptpKey) {
        if ($null -ne $orig3) {
            Set-ItemProperty -Path $ptpKey -Name 'ThreeFingerTapEnabled' -Value ([int]$orig3.ThreeFingerTapEnabled) -Type DWord -Force
        } else {
            Remove-ItemProperty -Path $ptpKey -Name 'ThreeFingerTapEnabled' -ErrorAction SilentlyContinue
        }
        if ($null -ne $orig4) {
            Set-ItemProperty -Path $ptpKey -Name 'FourFingerTapEnabled' -Value ([int]$orig4.FourFingerTapEnabled) -Type DWord -Force
        } else {
            Remove-ItemProperty -Path $ptpKey -Name 'FourFingerTapEnabled' -ErrorAction SilentlyContinue
        }
        Write-Host "Restored original Windows 3- and 4-finger tap settings." -ForegroundColor Cyan
    }
}
