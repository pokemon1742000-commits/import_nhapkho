# Keep native MSVC object paths short. Long Cargo target paths can trigger cl.exe D8050.
$ErrorActionPreference = 'Stop'
$env:CARGO_TARGET_DIR = Join-Path $env:USERPROFILE 'pnk-target'
$manifest = Join-Path $PSScriptRoot 'Cargo.toml'

if ($args.Count -eq 0) {
    cargo build --manifest-path $manifest
} else {
    cargo @args --manifest-path $manifest
}
exit $LASTEXITCODE
