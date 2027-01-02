param([switch]$Run)
$ErrorActionPreference = 'Stop'
Push-Location (Split-Path $PSScriptRoot)
$oldLevels = $env:RNKIT_BAKE_LEVELS
try {
    if (!$oldLevels -and (Test-Path -PathType Container levels)) {
        $env:RNKIT_BAKE_LEVELS = (Resolve-Path levels).Path
    }
    cargo build --locked --profile play -p rnkit-gallery --bin rnkit-gallery
    if ($LASTEXITCODE -ne 0) { throw 'Build failed' }
    $target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { 'target' }
    $file = Join-Path $target 'Sunward.exe'
    Copy-Item (Join-Path $target 'play/rnkit-gallery.exe') $file -Force
    Copy-Item (Join-Path $PSScriptRoot 'check-windows.cmd') $target -Force
    Write-Output (Resolve-Path $file).Path
    if ($Run) { & $file }
} finally {
    $env:RNKIT_BAKE_LEVELS = $oldLevels
    Pop-Location
}
