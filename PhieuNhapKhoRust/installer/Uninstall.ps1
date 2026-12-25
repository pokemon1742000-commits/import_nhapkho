param(
    [switch]$RemovePreviews
)

$ErrorActionPreference = 'Stop'
$appDir = $PSScriptRoot
$exeName = 'Phieu_nhap_kho.exe'
$appName = 'Phieu Nhap Kho'
$uninstallKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\PhieuNhapKho'

try {
    $running = @(Get-CimInstance Win32_Process -Filter "Name='$exeName'" -ErrorAction SilentlyContinue | Where-Object { $_.ExecutablePath -eq (Join-Path $appDir $exeName) })
    if ($running.Count -gt 0) { throw 'Close the application before uninstalling.' }

    $shell = New-Object -ComObject WScript.Shell
    $startMenu = Join-Path ([Environment]::GetFolderPath('StartMenu')) 'Programs'
    foreach ($path in @((Join-Path $startMenu "$appName.lnk"), (Join-Path ([Environment]::GetFolderPath('Desktop')) "$appName.lnk"))) {
        if (Test-Path -LiteralPath $path) {
            $shortcut = $shell.CreateShortcut($path)
            if ($shortcut.TargetPath -eq (Join-Path $appDir $exeName)) {
                Remove-Item -LiteralPath $path -Force
            }
        }
    }
    if (Test-Path -LiteralPath $uninstallKey) {
        $entry = Get-ItemProperty -LiteralPath $uninstallKey
        if ($entry.InstallLocation -eq $appDir) { Remove-Item -LiteralPath $uninstallKey -Force }
    }
    foreach ($name in @($exeName, 'Thamkhao.xlsx', 'Uninstall.ps1')) {
        $path = Join-Path $appDir $name
        if (Test-Path -LiteralPath $path) { Remove-Item -LiteralPath $path -Force }
    }
    if ($RemovePreviews) {
        $previews = Join-Path $appDir 'previews'
        if (Test-Path -LiteralPath $previews) { Remove-Item -LiteralPath $previews -Recurse -Force }
    }
    Write-Host 'Uninstalled. Preview files were preserved if present.'
    exit 0
} catch {
    Write-Error "Uninstall failed: $_"
    exit 1
}
