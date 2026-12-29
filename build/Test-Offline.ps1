# Windows x64, PowerShell 7. Uses only synthetic data and a record-only receiver.
param([string]$Python = 'python')
$ErrorActionPreference = 'Stop'
$meta = cargo metadata --format-version 1 --locked --no-deps | ConvertFrom-Json
if ($LASTEXITCODE) {throw 'Cargo metadata failed'}
$targetDir = Join-Path $meta.target_directory 'release'
$fixture = Join-Path (Get-Location) 'tmp\fixture'
$local = Join-Path $fixture 'local\OrcaBridge'
New-Item -ItemType Directory -Force $local | Out-Null
cargo build --release --locked --features offline-test
if ($LASTEXITCODE) {throw 'Offline build failed'}
Copy-Item -LiteralPath (Join-Path $targetDir 'OrcaBridge.exe') -Destination $local -Force
$fx="$env:WINDIR\Microsoft.NET\Framework64\v4.0.30319"
& "$fx\csc.exe" /nologo /target:winexe "/out:$local\OrcaBridgeFixture.exe" /r:System.Web.dll /r:System.Xaml.dll "/r:$fx\WPF\WindowsBase.dll" "/r:$fx\WPF\PresentationFramework.dll" "/r:$fx\WPF\PresentationCore.dll" build\OrcaBridgeFixture.cs
if ($LASTEXITCODE) {throw 'Receiver build failed'}
New-Item -ItemType File -Force "$local\record-only" | Out-Null
$prevLocal=$env:LOCALAPPDATA
$prevRoam=$env:APPDATA
try {
    $env:LOCALAPPDATA = Join-Path $fixture 'local'
    $env:APPDATA = Join-Path $fixture 'roaming'
    & $Python -B -I build/tests/plugin.py
    if ($LASTEXITCODE) {throw 'Integration test failed'}
} finally {
    $env:LOCALAPPDATA=$prevLocal
    $env:APPDATA=$prevRoam
}
cargo build --release --locked
if ($LASTEXITCODE) {throw 'Production build failed'}
