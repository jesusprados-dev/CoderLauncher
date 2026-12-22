# Builds the executable that goes into a GitHub release, without the paths of the
# machine that compiles it (Rust embeds them in panic messages).
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot

$cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { "$env:USERPROFILE\.cargo" }
$flags = @(
    '-C', 'target-feature=+crt-static'
    "--remap-path-prefix=$cargoHome=cargo"
    "--remap-path-prefix=$PSScriptRoot=coderlauncher"
    "--remap-path-prefix=$env:USERPROFILE=home"
    '-C', 'link-arg=/PDBALTPATH:%_PDB%'
)
# Separated by 0x1F so that paths with spaces survive.
$env:CARGO_ENCODED_RUSTFLAGS = $flags -join [char]0x1f

# cargo reports progress on stderr, which Windows PowerShell treats as an error
# when redirected: judge it by its exit code.
$ErrorActionPreference = 'Continue'
cargo build --release --target-dir target\dist
if ($LASTEXITCODE -ne 0) { throw 'The build failed.' }
$ErrorActionPreference = 'Stop'

New-Item -ItemType Directory -Force dist | Out-Null
Copy-Item target\dist\release\coderlauncher.exe dist\CoderLauncher.exe -Force

$bytes = [IO.File]::ReadAllBytes("$PSScriptRoot\dist\CoderLauncher.exe")
$content = [Text.Encoding]::GetEncoding(28591).GetString($bytes)
foreach ($private in $env:USERPROFILE, $PSScriptRoot, "\$env:USERNAME\") {
    if ($content.IndexOf($private, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        throw "The executable still contains '$private'."
    }
}

$hash = (Get-FileHash dist\CoderLauncher.exe -Algorithm SHA256).Hash.ToLower()
"dist\CoderLauncher.exe  SHA256 $hash"
