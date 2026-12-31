# Run from the repository root with PowerShell 7 after a normal Windows x64 build.
param([string]$Target = 'x86_64-pc-windows-gnu')
$ErrorActionPreference = 'Stop'
$meta = cargo metadata --format-version 1 --locked --filter-platform $Target | ConvertFrom-Json -AsHashtable
if ($LASTEXITCODE -ne 0) { throw 'Cargo metadata failed' }
$version = ($meta.packages | Where-Object name -eq 'orca-bridge').version
New-Item -ItemType Directory -Force -Path dist | Out-Null
$loader=Join-Path (Split-Path ($meta.packages | Where-Object name -eq 'webview2-com-sys').manifest_path) 'x64\WebView2Loader.dll'
Copy-Item -LiteralPath $loader -Destination 'dist\WebView2Loader.dll' -Force
$exe=Join-Path $meta.target_directory 'release\OrcaBridge.exe'
$manager=Join-Path $meta.target_directory 'release\OrcaBridgeManager.exe'
if ([Text.Encoding]::ASCII.GetString([IO.File]::ReadAllBytes($exe)).Contains('OrcaBridgeFixture.exe')) {
    throw 'Do not distribute a fixture build.'
}
Copy-Item -LiteralPath $exe,$manager,'build/Install-OrcaBridge.ps1','src/plugin/orca_bridge_plugin_any.py','src/plugin/OrcaBridge-P1S.json','docs/USER-GUIDE.md' -Destination dist -Force
$payload=@('OrcaBridge.exe','orca_bridge_plugin_any.py','OrcaBridge-P1S.json')
$manifest=[ordered]@{product='OrcaBridge';schema=1;version=$version;sha256=[ordered]@{}}
foreach ($name in $payload) {
    $manifest.sha256[$name]=(Get-FileHash -LiteralPath "dist\$name" -Algorithm SHA256).Hash.ToLowerInvariant()
}
if (!(Select-String -LiteralPath 'dist/orca_bridge_plugin_any.py' -SimpleMatch "# version = ""$version""")) { throw 'Adapter version mismatch' }
foreach ($binary in @($exe,$manager)) {
    if ((Get-Item -LiteralPath $binary).VersionInfo.ProductVersion -ne $version) { throw "Version mismatch $binary" }
}
$manifest | ConvertTo-Json | Set-Content -LiteralPath 'dist/manifest.json' -Encoding utf8NoBOM
$links="https://github.com/Jirkas-prog/orca-bridge/raw/v$version"
$readme = (Get-Content 'README.md' -Raw).Replace('docs/USER-GUIDE.md','USER-GUIDE.md').Replace('docs/DEVELOPMENT.md',"https://github.com/Jirkas-prog/orca-bridge/blob/v$version/docs/DEVELOPMENT.md").Replace('docs/setup.png',"$links/docs/setup.png").Replace('store/orca-bridge/icon.png',"$links/store/orca-bridge/icon.png")
Set-Content -LiteralPath dist/README.md -Value $readme -Encoding utf8
$notices = [Text.StringBuilder]::new()
[void]$notices.AppendLine('OrcaBridge | Windows x64 dependency and font notices')
[void]$notices.AppendLine('WebView2Loader.dll | Microsoft Edge WebView2 SDK | Microsoft Corporation')
foreach ($p in $meta.packages | Sort-Object name,version) {
    if ($p.name -eq 'orca-bridge') { continue }
    [void]$notices.AppendLine("`n----- $($p.name) $($p.version) | $($p.license) -----")
    [void]$notices.AppendLine("https://crates.io/crates/$($p.name)/$($p.version)")
    $base = Split-Path $p.manifest_path
    $licenses = @(Get-ChildItem -LiteralPath $base -File | Where-Object Name -Match '^(COPYING|license|notice)')
    if ($p.name -eq 'epaint_default_fonts') {
        $licenses += @(Get-ChildItem -LiteralPath $base -Recurse -Filter '*.txt' -File)
    }
    foreach ($notice in $licenses | Sort-Object Name) {
        [void]$notices.AppendLine($notice.Name)
        [void]$notices.AppendLine([IO.File]::ReadAllText($notice.FullName))
    }
}
Set-Content -LiteralPath dist/THIRD-PARTY.txt -Value $notices.ToString() -Encoding utf8
$libNotice=if($env:RUST_COPYRIGHT){$env:RUST_COPYRIGHT}else{Join-Path (rustc --print sysroot) 'share/doc/rust/COPYRIGHT-library.html'}
if(Test-Path -LiteralPath $libNotice){
    Copy-Item -LiteralPath $libNotice -Destination 'dist/COPYRIGHT-library.html' -Force
    if((Get-FileHash $libNotice).Hash -ne (Get-FileHash 'dist/COPYRIGHT-library.html').Hash){throw 'Rust notice mismatch'}
}else{throw 'Set RUST_COPYRIGHT to COPYRIGHT-library.html from the matching Rust toolchain'}
$names=$payload+@('WebView2Loader.dll','manifest.json','OrcaBridgeManager.exe','Install-OrcaBridge.ps1','README.md','USER-GUIDE.md','THIRD-PARTY.txt','COPYRIGHT-library.html')
$zip="OrcaBridge-$version-windows-x64.zip"
$paths=$names | ForEach-Object {Join-Path dist $_}
Compress-Archive -LiteralPath $paths -DestinationPath "dist\$zip" -Force
$hashes = foreach ($name in $names + @($zip)) {
    $value = (Get-FileHash -Algorithm SHA256 -LiteralPath "dist\$name").Hash.ToLowerInvariant()
    "$value  $name"
}
Set-Content -LiteralPath dist/SHA256SUMS.txt -Value $hashes -Encoding ascii
$archive=[IO.Compression.ZipFile]::OpenRead((Resolve-Path "dist\$zip"))
try {
    if ($archive.Entries.Count -ne $names.Count) { throw 'Unexpected file count' }
    foreach ($name in $names) {
        $stream = $archive.GetEntry($name).Open()
        try {
            if ((Get-FileHash -InputStream $stream).Hash -ne (Get-FileHash -LiteralPath "dist\$name").Hash) {
                throw "Archive mismatch $name"
            }
        } finally { $stream.Dispose() }
    }
} finally { $archive.Dispose() }
Write-Output "Verified $zip"

$msi="OrcaBridge-$version-x64.msi"
New-Item -ItemType Directory -Force -Path tmp | Out-Null
$bundle='tmp\OrcaBridge-plugin.zip'
$parts=@($payload+'manifest.json' | ForEach-Object {Join-Path dist $_})
Compress-Archive -LiteralPath $parts -DestinationPath $bundle -Force
$wix=if ($env:WIX_EXE) {$env:WIX_EXE} else {(Get-Command wix.exe).Source}
& $wix build 'installer\OrcaBridge.wxs' -arch x64 -d "Version=$version" -intermediateFolder 'tmp\wix-obj' -pdb 'tmp\OrcaBridge.wixpdb' -o "tmp\$msi"
if ($LASTEXITCODE) {throw 'MSI build failed'}
& $wix msi decompile "tmp\$msi" -o 'tmp\msi-test.wxs' -x 'tmp\msi-check'
if ($LASTEXITCODE) {throw 'MSI verification failed'}
[xml]$package = Get-Content 'tmp\msi-test.wxs' -Encoding UTF8 -Raw
if ($package.Wix.Package.Version -ne $version) {throw 'Version mismatch'}
$links = @($package.SelectNodes("//*[local-name()='Shortcut']"))
if ($links.Count -ne 1 -or $links[0].Directory -ne 'ProgramMenuFolder' -or $links[0].Target -ne '[#ManagerExe]') {
    throw 'Only the Start menu shortcut to the manager is expected'
}
$files=@{WebLoader=$loader;ManagerExe=$manager;PluginZip=$bundle;UserGuide='docs\USER-GUIDE.md';Notices='dist\THIRD-PARTY.txt';RustNotices='dist\COPYRIGHT-library.html'}
foreach($id in $files.Keys){
    if((Get-FileHash $files[$id]).Hash -ne (Get-FileHash "tmp\msi-check\File\$id").Hash){throw "MSI payload mismatch $id"}
}
Copy-Item -LiteralPath "tmp\$msi" -Destination "dist\$msi" -Force
$hash=(Get-FileHash -LiteralPath "dist\$msi").Hash
if ($hash -ne (Get-FileHash "tmp\$msi").Hash) {throw 'MSI copy failed'}
"$hash  $msi" | Set-Content -LiteralPath "dist\$msi.sha256" -Encoding ASCII
Write-Output "Verified $msi $hash"

# Build a self-contained Rust installer for the Store's verified Setup download.
$env:ORCABRIDGE_MSI=(Get-Item -LiteralPath "dist\$msi").FullName
$rc=if ($env:RC_EXE) {$env:RC_EXE} else {(Get-Command rc.exe).Source}
$setup='OrcaBridge-Setup.exe'
$root=(Get-Location).Path
$work=Join-Path $meta.target_directory 'bridge-setup'
New-Item -ItemType Directory -Force -Path $work | Out-Null
Push-Location build
try {
    & $rc /nologo /dOrcaSetup /fo "$work\setup.res" app.rc
    if($LASTEXITCODE){throw 'Setup resource compiler failed'}
}finally{Pop-Location}
$obj="$work\setup.res"
if ($Target.EndsWith('-gnu')) {
    $obj="$work\setup.obj"
    & "$env:WINDIR\Microsoft.NET\Framework64\v4.0.30319\cvtres.exe" /nologo /machine:x64 "/out:$obj" "$work\setup.res"
    if($LASTEXITCODE){throw 'Setup resource conversion failed'}
}
$sysrootFlags=@($env:RUSTFLAGS -split ' ' | Where-Object {$_ -like '--sysroot=*'})
& rustc @sysrootFlags --edition 2021 --target $Target --remap-path-prefix "$root=/source" --remap-path-prefix "$env:USERPROFILE=/user" -C "link-arg=$obj" -C strip=symbols -O build/setup.rs -o "$work\$setup"
if($LASTEXITCODE){throw 'Setup compilation failed'}
Copy-Item -LiteralPath "$work\$setup" -Destination "dist\$setup" -Force
$setupHash=(Get-FileHash "dist\$setup").Hash
if($setupHash -ne (Get-FileHash "$work\$setup").Hash){throw 'Setup copy failed'}
"$setupHash  $setup" | Set-Content "dist\$setup.sha256" -Encoding ASCII
$extracted=Join-Path $work ("verify-"+[guid]::NewGuid()+".msi")
$proc=Start-Process -FilePath "$root\dist\$setup" -ArgumentList ('--extract "'+$extracted+'"') -Wait -WindowStyle Hidden -PassThru
if($proc.ExitCode -ne 0 -or (Get-FileHash $extracted).Hash -ne $hash){throw 'Embedded MSI mismatch'}
Remove-Item -LiteralPath $extracted
Write-Output "Verified $setup $setupHash"
