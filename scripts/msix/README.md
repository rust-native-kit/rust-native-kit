# Check Windows packaging

On Windows x64, install the Windows SDK, MSVC, .NET 8 SDK, Rust for
`x86_64-pc-windows-msvc` and the normal package restore prerequisites.
Run these commands in the repository root with default Cargo compiler flags.

```powershell
cargo build --locked -p rnkit-cli
dotnet run --project scripts/msix/Check.csproj -c Release -- target/debug/rnkit.exe "target/MSIX Reader"
```

Choose a new output directory on each run. The project and its outputs
remain available for inspection. For a local release rehearsal, use the
staged CLI and a directory under its Cargo patch root, then append
`--registry`. The check runs no installer or signing tools.

The test creates a Windows reader, changes the app-owned package version,
adds a Korean title with an ampersand, two URL schemes and a custom icon,
then builds the [unsigned MSIX](../../docs/release.md#windows-packages).
It opens the archive to check the release payload, Rust DLL imports,
identity, manifest, protocols, sizes and pixels of all three logos.
It removes the custom settings, rebuilds in place and checks that stale
metadata and assets are gone. It builds a [portable ZIP](../../docs/release.md#windows-packages)
and verifies the bundled runtime, WinUI and Rust DLL, archive paths and
runtime configuration. It ends with a normal unpackaged build.
The [Windows reader checks](../reader/README.md) exercise that executable.
Test the signed package and protocol registration on a clean machine
as a separate step before distribution.
