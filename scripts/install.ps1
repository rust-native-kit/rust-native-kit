$ErrorActionPreference = 'Stop'
$root = if ($env:CARGO_INSTALL_ROOT) { $env:CARGO_INSTALL_ROOT } elseif ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $HOME '.cargo' }
$bin = Join-Path $root 'bin'
cargo install --locked --path (Join-Path $PSScriptRoot '../tools/rnkit-cli') --root $root
if ($LASTEXITCODE -ne 0) { throw "Cargo install failed ($LASTEXITCODE)" }
$userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
if (($userPath -split ';') -notcontains $bin) {
    [Environment]::SetEnvironmentVariable('Path', "$bin;$userPath", 'User')
}
if (($env:Path -split ';') -notcontains $bin) { $env:Path = "$bin;$env:Path" }
& (Join-Path $bin 'rnkit.exe') --version
