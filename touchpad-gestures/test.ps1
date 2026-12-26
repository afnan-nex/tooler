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

# Temporarily configure Windows Precision TouchPad (custom 3F slide: Up/Down=0, L/R=1 Switch apps)
$regNames = @(
    'ThreeFingerTapEnabled',
    'FourFingerTapEnabled',
    'ThreeFingerSlideEnabled',
    'ThreeFingerUp',
    'ThreeFingerDown',
    'ThreeFingerLeft',
    'ThreeFingerRight'
)
$orig = @{}
foreach ($name in $regNames) {
    $orig[$name] = Get-ItemProperty -Path $ptpKey -Name $name -ErrorAction SilentlyContinue
}

try {
    if (Test-Path $ptpKey) {
        Set-ItemProperty -Path $ptpKey -Name 'ThreeFingerTapEnabled' -Value 0 -Type DWord -Force
        Set-ItemProperty -Path $ptpKey -Name 'FourFingerTapEnabled' -Value 0 -Type DWord -Force
        Set-ItemProperty -Path $ptpKey -Name 'ThreeFingerSlideEnabled' -Value 65535 -Type DWord -Force
        Set-ItemProperty -Path $ptpKey -Name 'ThreeFingerUp' -Value 0 -Type DWord -Force
        Set-ItemProperty -Path $ptpKey -Name 'ThreeFingerDown' -Value 0 -Type DWord -Force
        Set-ItemProperty -Path $ptpKey -Name 'ThreeFingerLeft' -Value 1 -Type DWord -Force
        Set-ItemProperty -Path $ptpKey -Name 'ThreeFingerRight' -Value 1 -Type DWord -Force
        Write-Host "Configured registry: 3F/4F taps=0, 3F slide=Custom (Up/Down=0 daemon, L/R=1 native Switch apps)." -ForegroundColor Yellow
        Write-Host "Note: Windows caches these in explorer.exe. To apply immediately, restart explorer.exe (Stop-Process -Name explorer -Force) or sign out/in." -ForegroundColor DarkYellow
    }

    & $exe --debug @args
} finally {
    if (Test-Path $ptpKey) {
        foreach ($name in $regNames) {
            if ($null -ne $orig[$name]) {
                Set-ItemProperty -Path $ptpKey -Name $name -Value ([int]$orig[$name].$name) -Type DWord -Force
            } else {
                Remove-ItemProperty -Path $ptpKey -Name $name -ErrorAction SilentlyContinue
            }
        }
        Write-Host "Restored original Windows Precision TouchPad settings." -ForegroundColor Cyan
    }
}
