# Downloads a pinned shinchiro mpv-dev-x86_64 build, checks its SHA-256, and
# writes an MSVC import library next to libmpv-2.dll.
#
# The 20261111 dev archive ships libmpv-2.dll and libmpv.dll.a (MinGW), not mpv.def.
# This script writes mpv.def from `dumpbin /exports` when the archive has none,
# then builds the import library with the required command:
#   lib.exe /def:mpv.def /name:libmpv-2.dll /machine:x64 /out:mpv.lib
# `/name` is required. Without it the import library points at mpv.dll and the
# binaries fail to start.
#
# Run from a Visual Studio developer prompt (dumpbin and lib.exe must be on PATH).
# Prints the MPV_DIR folder (mpv.lib and libmpv-2.dll). Put that folder on PATH
# before running tests.

$ErrorActionPreference = 'Stop'

$Url = 'https://github.com/shinchiro/mpv-winbuild-cmake/releases/download/20261111/mpv-dev-x86_64-20261111-git-bcde6b93cc.7z'
$Sha256 = '273c079b11ea5575822f972756f4c9a71149a5c10130353abeb8586738938452'

$Root = Split-Path -Parent $PSScriptRoot
# Not under target/. Swatinem/rust-cache restores that directory after this script runs
# and would wipe the SDK before build.rs looks for it.
$Dest = [System.IO.Path]::GetFullPath((Join-Path $Root 'mpv-windows'))
$Stamp = Join-Path $Dest '.source-sha256'
$Lib = Join-Path $Dest 'mpv.lib'
$Dll = Join-Path $Dest 'libmpv-2.dll'

if ((Test-Path $Stamp) -and (Test-Path $Lib) -and (Test-Path $Dll)) {
    $have = (Get-Content -Raw $Stamp).Trim().ToLowerInvariant()
    if ($have -eq $Sha256) {
        Write-Output $Dest
        exit 0
    }
}

if (-not (Get-Command lib.exe -ErrorAction SilentlyContinue)) {
    throw 'lib.exe is not on PATH. Run this script from a Visual Studio developer prompt (the CI job uses ilammy/msvc-dev-cmd).'
}
if (-not (Get-Command dumpbin.exe -ErrorAction SilentlyContinue)) {
    throw 'dumpbin.exe is not on PATH. Run this script from a Visual Studio developer prompt.'
}

$SevenZip = @(
    'C:\Program Files\7-Zip\7z.exe',
    'C:\Program Files (x86)\7-Zip\7z.exe'
) | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $SevenZip) {
    $cmd = Get-Command 7z -ErrorAction SilentlyContinue
    if ($cmd) { $SevenZip = $cmd.Source }
}
if (-not $SevenZip) {
    throw '7z.exe was not found. Install 7-Zip or run on a GitHub Windows runner, which includes it.'
}

if (Test-Path $Dest) {
    Remove-Item -Recurse -Force $Dest
}
New-Item -ItemType Directory -Force -Path $Dest | Out-Null

$Archive = Join-Path $Dest 'mpv-dev.7z'
Write-Host "Downloading $Url"
& curl.exe -fsSL -o $Archive $Url
if ($LASTEXITCODE -ne 0) {
    throw "download failed ($LASTEXITCODE): $Url"
}
$got = (Get-FileHash -Algorithm SHA256 $Archive).Hash.ToLowerInvariant()
if ($got -ne $Sha256) {
    throw "SHA-256 mismatch for $Url`nexpected $Sha256`ngot      $got"
}

& $SevenZip x -y "-o$Dest" $Archive | Out-Null
if ($LASTEXITCODE -ne 0) {
    throw "7z extract failed ($LASTEXITCODE)"
}
Remove-Item -Force $Archive

$FoundDll = Get-ChildItem -Path $Dest -Recurse -Filter 'libmpv-2.dll' | Select-Object -First 1
if (-not $FoundDll) {
    throw 'libmpv-2.dll was not in the archive'
}
if ($FoundDll.FullName -ne $Dll) {
    Copy-Item -Force $FoundDll.FullName $Dll
}

$Def = Join-Path $Dest 'mpv.def'
$FoundDef = Get-ChildItem -Path $Dest -Recurse -Filter 'mpv.def' | Select-Object -First 1
if ($FoundDef -and $FoundDef.FullName -ne $Def) {
    Copy-Item -Force $FoundDef.FullName $Def
} elseif (-not (Test-Path $Def)) {
    $raw = & dumpbin.exe /exports $Dll | Out-String
    $names = New-Object System.Collections.Generic.List[string]
    foreach ($line in ($raw -split '\r?\n')) {
        if ($line -match '^\s+\d+\s+[0-9A-Fa-f]+\s+[0-9A-Fa-f]+\s+(\S+)') {
            $names.Add($Matches[1])
        }
    }
    if ($names.Count -lt 10 -or -not ($names -contains 'mpv_create')) {
        throw "dumpbin /exports did not list mpv's client API in $Dll"
    }
    $lines = @('EXPORTS') + $names
    Set-Content -Path $Def -Value $lines -Encoding ascii
}

Push-Location $Dest
try {
    # lib.exe writes its banner to stdout. Callers capture this script's stdout as
    # MPV_DIR, so the banner must not join that stream.
    & lib.exe /def:mpv.def /name:libmpv-2.dll /machine:x64 /out:mpv.lib | Write-Host
    if ($LASTEXITCODE -ne 0) {
        throw "lib.exe failed ($LASTEXITCODE)"
    }
} finally {
    Pop-Location
}
if (-not (Test-Path $Lib)) {
    throw "lib.exe did not write $Lib"
}

Set-Content -Path $Stamp -Value $Sha256 -Encoding ascii -NoNewline
Write-Output $Dest
