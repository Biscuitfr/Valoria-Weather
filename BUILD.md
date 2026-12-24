# Building Valoria Noël 0.4 on Windows x64

Use Rust for x86_64-pc-windows-msvc (release built with rustc 1.100.0), Visual Studio C++ Build Tools, a Windows SDK and CMake for the MinHook dependency. Keep Cargo.lock. Cargo may need Internet access to fetch the locked dependencies on the first build.

Open a fresh PowerShell window in the directory containing Cargo.toml. In the Windows release archive, that directory is `source`. The output stays separate from your game.

```powershell
$env:CARGO_TARGET_DIR = Join-Path (Get-Location).Path 'target'
$ErrorActionPreference = 'Stop'
$env:CARGO_ENCODED_RUSTFLAGS = @(
    '-C', 'target-feature=+crt-static',
    "--remap-path-prefix=$env:USERPROFILE=home",
    "--remap-path-prefix=$((Get-Location).Path)=valoria",
    "--remap-path-prefix=$env:CARGO_TARGET_DIR=build"
) -join [char]31
cargo test --locked --target x86_64-pc-windows-msvc --lib --jobs 3
if ($LASTEXITCODE -ne 0) { throw 'Tests failed' }
cargo build --release --locked --target x86_64-pc-windows-msvc --jobs 3
if ($LASTEXITCODE -ne 0) { throw 'Build failed' }
$release = Join-Path $env:CARGO_TARGET_DIR 'x86_64-pc-windows-msvc\release'
Copy-Item -LiteralPath (Join-Path $release 'DynamicWeatherSeasons.dll') -Destination (Join-Path $release 'ValoriaNoelNatif.asi')
```

With a populated Cargo cache, both cargo commands can run with `--offline`. The DLL name comes from the original Cargo library. The ASI is a renamed copy. Only install one copy of the plugin.

## Release verification

The 0.4 public sources passed 350 library tests with 19 ignored. The development build logged successful ground cover, flake and distant grass shader activation, player detection and wheel detection on the configuration in the guide. The public binary was rebuilt with local paths remapped. Its in-game appearance has not been verified independently.

For a visual check, try a road beside grass and trees. Walk across it, drive back, turn the camera, then move away and return. Check tracks and tree coverage at both distances. Try presets 0 through 3 in free roam and confirm that the selected setting survives a restart.
