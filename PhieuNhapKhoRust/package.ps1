param(
    [switch]$Build
)

# ASCII messages are required for reliable parsing by Windows PowerShell 5.1.
$ErrorActionPreference = 'Stop'
$project = $PSScriptRoot
$release = Join-Path $env:USERPROFILE 'pnk-target\release\phieu_nhap_kho.exe'
$dist = Join-Path $project 'dist'
$setup = Join-Path $dist 'Phieu_nhap_kho_setup.exe'
$staging = Join-Path ([IO.Path]::GetTempPath()) ('pnk-single-setup-' + [guid]::NewGuid().ToString('N'))
$csc = 'C:\Windows\Microsoft.NET\Framework64\v4.0.30319\csc.exe'
$icon = Join-Path $project 'assets\warehouse-icon.ico'
$png = Join-Path $project 'assets\warehouse-icon-256.png'

if ($Build) {
    & (Join-Path $project 'build.ps1') build --release
    if ($LASTEXITCODE -ne 0) { throw "Release build failed: $LASTEXITCODE" }
}
if (-not (Test-Path -LiteralPath $release -PathType Leaf)) {
    throw 'Release executable not found. Run .\package.ps1 -Build first.'
}
if (-not (Test-Path -LiteralPath $csc -PathType Leaf)) {
    throw "NET Framework compiler not found: $csc"
}
if (-not (Test-Path -LiteralPath $icon -PathType Leaf) -or -not (Test-Path -LiteralPath $png -PathType Leaf)) {
    throw 'Missing icon. Run python -I .\installer\make_icon.py before packaging.'
}

$required = @(
    @{ Source = $release },
    @{ Source = (Join-Path $project 'template\Thamkhao.xlsx') },
    @{ Source = (Join-Path $project 'installer\Installer.cs') },
    @{ Source = (Join-Path $project 'installer\Uninstaller.cs') }
)
foreach ($item in $required) {
    if (-not (Test-Path -LiteralPath $item.Source -PathType Leaf)) {
        throw "Missing file: $($item.Source)"
    }
}

try {
    New-Item -ItemType Directory -Path $staging -Force | Out-Null
    if (-not (Test-Path -LiteralPath $dist)) {
        New-Item -ItemType Directory -Path $dist -Force | Out-Null
    }

    $uninstaller = Join-Path $staging 'Uninstall.exe'
    & $csc /nologo /target:winexe /platform:anycpu /optimize+ /win32icon:"$icon" /reference:System.Windows.Forms.dll /out:"$uninstaller" "$($required[3].Source)"
    if ($LASTEXITCODE -ne 0) { throw "Uninstaller compilation failed: $LASTEXITCODE" }

    $resourceArgs = @(
        "/resource:$release,PhieuNhapKhoInstaller.app.exe",
        "/resource:$($required[1].Source),PhieuNhapKhoInstaller.template.xlsx",
        "/resource:$uninstaller,PhieuNhapKhoInstaller.uninstaller.exe",
        "/resource:$icon,PhieuNhapKhoInstaller.icon.ico"
    )
    & $csc /nologo /target:winexe /platform:anycpu /optimize+ /win32icon:"$icon" /reference:System.Windows.Forms.dll /out:"$setup" $resourceArgs[0] $resourceArgs[1] $resourceArgs[2] $resourceArgs[3] "$($required[2].Source)"
    if ($LASTEXITCODE -ne 0) { throw "Single-file installer compilation failed: $LASTEXITCODE" }

    $setupInfo = Get-Item -LiteralPath $setup
    if ($setupInfo.Length -lt 1024) { throw 'Installer has an unexpected file size.' }
    Write-Host "Created one-file installer: $setup"
    Write-Host ('Size: {0:N1} MB' -f ($setupInfo.Length / 1MB))
    $handoff = Join-Path $dist 'HUONG_DAN_CAI_DAT.txt'
    Copy-Item -LiteralPath (Join-Path $project 'installer\HUONG_DAN_CAI_DAT.txt') -Destination $handoff -Force
} finally {
    if (Test-Path -LiteralPath $staging) { Remove-Item -LiteralPath $staging -Recurse -Force }
}
