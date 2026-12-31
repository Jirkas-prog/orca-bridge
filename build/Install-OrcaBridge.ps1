# Windows per-user install. Only adds new files. It does not open or close any app.
[CmdletBinding()]
param([string]$OrcaData = (Join-Path $env:APPDATA 'OrcaSlicer'),
      [string]$AccountFolder = '',
      [switch]$ManagerOnly,
      [string]$ProgramsFolder = [Environment]::GetFolderPath('Programs'))
$ErrorActionPreference = 'Stop'
$root = Join-Path $env:LOCALAPPDATA 'OrcaBridge'
$plugin = 'orca_bridge_plugin_any.py'
$dir = Join-Path $OrcaData "orca_plugins\$plugin"
$accounts = Join-Path $OrcaData 'user'
if (!(Test-Path -LiteralPath (Join-Path $OrcaData 'OrcaSlicer.conf') -PathType Leaf)) {
    throw 'Nejdřív spusť Orcu. / Open OrcaSlicer first.'
}
if (!$ManagerOnly -and (Get-Process -Name 'orca-slicer','OrcaSlicer','OrcaBridge' -ErrorAction SilentlyContinue)) {
    throw 'Nejdřív zavři Orcu a OrcaBridge. / Close Orca and OrcaBridge first.'
}
$manager=Join-Path $root 'OrcaBridgeManager.exe'
$files=@(@{src='OrcaBridgeManager.exe';dest=$manager},@{src='WebView2Loader.dll';dest=(Join-Path $root 'WebView2Loader.dll')})
if (!$ManagerOnly) {
    $users = @(Get-ChildItem -LiteralPath $accounts -Directory | Where-Object { $_.Name -match '^[A-Za-z0-9_-]+$' -and $_.Name -ne 'default' -and (Test-Path -LiteralPath (Join-Path $_.FullName 'machine')) })
    if (!$AccountFolder) {
        if ($users.Count -gt 1) { throw 'Zadej -AccountFolder. / Choose the user folder with -AccountFolder.' }
        $AccountFolder = if ($users.Count) { $users[0].Name } else { 'default' }
    }
    if ($AccountFolder -notmatch '^[A-Za-z0-9_-]+$') { throw 'Neplatný profil. / Invalid profile.' }
    $machine = Join-Path $accounts "$AccountFolder\machine"
    if (!(Test-Path -LiteralPath $machine -PathType Container)) {throw 'Chybí složka tiskáren. / Missing machine directory.'}
    $files += @(
        @{src='OrcaBridge.exe'; dest=(Join-Path $root 'OrcaBridge.exe')},
        @{src=$plugin; dest=(Join-Path $dir $plugin)},
        @{src='OrcaBridge-P1S.json'; dest=(Join-Path $machine 'OrcaBridge P1S 0.4.json')}
    )
}
$manifest=Get-Content -LiteralPath (Join-Path $PSScriptRoot 'manifest.json') -Raw | ConvertFrom-Json
if ($manifest.version -ne '1.3.0' -or $manifest.product -ne 'OrcaBridge') {throw 'Chybná verze. / Wrong version.'}
$payload=@('OrcaBridge.exe',$plugin,'OrcaBridge-P1S.json')
foreach ($name in $payload) {
    if ((Get-FileHash -LiteralPath (Join-Path $PSScriptRoot $name)).Hash -ne $manifest.sha256.$name) {
        throw 'Poškozený balíček. / Damaged package.'
    }
}
$link=Join-Path $ProgramsFolder 'OrcaBridge – Správa doplňku.lnk'
$shell=New-Object -ComObject WScript.Shell
if ((Test-Path -LiteralPath $link) -and $shell.CreateShortcut($link).TargetPath -ne $manager) {
    throw 'Zástupce už existuje. / Shortcut already exists.'
}
$state = Join-Path $dir '.install_state.json'
foreach ($file in $files) {
    $file.src = Join-Path $PSScriptRoot $file.src
    $file.hash = (Get-FileHash -LiteralPath $file.src -Algorithm SHA256).Hash
    if ((Test-Path -LiteralPath $file.dest) -and (Get-FileHash -LiteralPath $file.dest -Algorithm SHA256).Hash -ne $file.hash) {
        throw 'Cílový soubor je odlišný. / Existing file differs. No files replaced.'
    }
}
$dirs=@($root,$ProgramsFolder)
if (!$ManagerOnly) { $dirs+=$dir }
foreach ($d in $dirs) {
    if (!(Test-Path -LiteralPath $d)) { New-Item -ItemType Directory -Path $d | Out-Null }
}
foreach ($file in $files) {
    if (!(Test-Path -LiteralPath $file.dest)) { [IO.File]::Copy($file.src,$file.dest,$false) }
    if ((Get-FileHash -LiteralPath $file.dest -Algorithm SHA256).Hash -ne $file.hash) {
        throw 'Kontrolní součet nesouhlasí. / Hash mismatch.'
    }
}
# Let Orca ask for permissions on first load. Never grant permissions for the user.
if (!$ManagerOnly -and !(Test-Path -LiteralPath $state)) {
    $data = '{"installed_from":"local","installed_version":"1.3.0","plugin_name":"OrcaBridge","enabled":true}'
    $stream=[IO.File]::Open($state,[IO.FileMode]::CreateNew,[IO.FileAccess]::Write)
    try { $bytes=[Text.Encoding]::UTF8.GetBytes($data); $stream.Write($bytes,0,$bytes.Length) }
    finally { $stream.Dispose() }
}
$cache=Join-Path $root 'current.zip'
if (!(Test-Path -LiteralPath $cache)) {
    $sources=@($payload+'manifest.json' | ForEach-Object {Join-Path $PSScriptRoot $_})
    Compress-Archive -LiteralPath $sources -DestinationPath $cache
}
if (!(Test-Path -LiteralPath $link)) {
    $shortcut=$shell.CreateShortcut($link)
    $shortcut.TargetPath=$manager
    $shortcut.WorkingDirectory=$root
    $shortcut.IconLocation="$manager,0"
    $shortcut.Description='OrcaBridge – Správa doplňku / Plugin manager'
    $shortcut.Save()
}
if ($ManagerOnly) {
    Write-Output 'OrcaBridge Manager 1.3.0 | Doplněk zůstal beze změny. / Plugin unchanged.'
    return
}
Write-Output 'OrcaBridge 1.3.0 | Po restartu Orcy vyber OrcaBridge P1S 0.4. / Restart Orca and select OrcaBridge P1S 0.4.'
