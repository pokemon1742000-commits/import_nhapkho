param(
    [string]$InstallDir = (Join-Path $env:LOCALAPPDATA 'PhieuNhapKho'),
    [switch]$NoShortcuts
)

$ErrorActionPreference = 'Stop'
$source = $PSScriptRoot
$appName = 'Phieu Nhap Kho'
$exeName = 'Phieu_nhap_kho.exe'

try {
    foreach ($name in @($exeName, 'Thamkhao.xlsx', 'Uninstall.ps1')) {
        if (-not (Test-Path -LiteralPath (Join-Path $source $name) -PathType Leaf)) {
            throw "Missing installer file: $name"
        }
    }
    if (-not (Test-Path -LiteralPath $InstallDir)) {
        New-Item -ItemType Directory -Path $InstallDir -Force | Out-Null
    }
    foreach ($name in @($exeName, 'Uninstall.ps1')) {
        Copy-Item -LiteralPath (Join-Path $source $name) -Destination (Join-Path $InstallDir $name) -Force
    }
    $installedTemplate = Join-Path $InstallDir 'Thamkhao.xlsx'
    if (-not (Test-Path -LiteralPath $installedTemplate)) {
        Copy-Item -LiteralPath (Join-Path $source 'Thamkhao.xlsx') -Destination $installedTemplate
    }

    if (-not $NoShortcuts) {
        $shell = New-Object -ComObject WScript.Shell
        $startMenu = Join-Path ([Environment]::GetFolderPath('StartMenu')) 'Programs'
        $locations = @((Join-Path $startMenu "$appName.lnk"), (Join-Path ([Environment]::GetFolderPath('Desktop')) "$appName.lnk"))
        foreach ($path in $locations) {
            $shortcut = $shell.CreateShortcut($path)
            $shortcut.TargetPath = Join-Path $InstallDir $exeName
            $shortcut.WorkingDirectory = $InstallDir
            $shortcut.Description = 'Create warehouse receipt forms'
            $shortcut.Save()
        }
        $uninstallKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\PhieuNhapKho'
        if (-not (Test-Path -LiteralPath $uninstallKey)) { New-Item -Path $uninstallKey -Force | Out-Null }
        $uninstallCommand = '"{0}" -NoProfile -File "{1}"' -f (Join-Path $PSHOME 'powershell.exe'), (Join-Path $InstallDir 'Uninstall.ps1')
        New-ItemProperty -LiteralPath $uninstallKey -Name DisplayName -Value $appName -PropertyType String -Force | Out-Null
        New-ItemProperty -LiteralPath $uninstallKey -Name DisplayVersion -Value '0.1.0' -PropertyType String -Force | Out-Null
        New-ItemProperty -LiteralPath $uninstallKey -Name InstallLocation -Value $InstallDir -PropertyType String -Force | Out-Null
        New-ItemProperty -LiteralPath $uninstallKey -Name UninstallString -Value $uninstallCommand -PropertyType String -Force | Out-Null
        New-ItemProperty -LiteralPath $uninstallKey -Name NoModify -Value 1 -PropertyType DWord -Force | Out-Null
        New-ItemProperty -LiteralPath $uninstallKey -Name NoRepair -Value 1 -PropertyType DWord -Force | Out-Null
    }
    Write-Host "Installed to: $InstallDir"
    exit 0
} catch {
    Write-Error "Installation failed: $_"
    exit 1
}
