# Builds the files of a release in dist/: installer, portable program and checksums.
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
Push-Location $root
try {
    $version = [regex]::Match((Get-Content Cargo.toml -Raw), '(?m)^version = "([\d.]+)"').Groups[1].Value

    # NSIS from the PATH, its usual folder, or the copy that electron-builder keeps.
    $makensis = @(
        (Get-Command makensis -ErrorAction SilentlyContinue).Source
        "${env:ProgramFiles(x86)}\NSIS\makensis.exe"
        (Get-Item "$env:LOCALAPPDATA\electron-builder\Cache\nsis-3*\*\makensis.exe" -ErrorAction SilentlyContinue).FullName
    ) | Where-Object { $_ -and (Test-Path $_) } | Select-Object -First 1
    if (-not $makensis) { throw 'NSIS is missing: winget install NSIS.NSIS' }

    # Terminals opened before installing Rust do not have it in the PATH yet.
    $env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
    cargo build --release --locked
    if ($LASTEXITCODE) { throw 'The build failed' }

    if (Test-Path dist) { Remove-Item dist -Recurse }
    New-Item -ItemType Directory dist | Out-Null
    & $makensis /V2 /INPUTCHARSET UTF8 "/DVERSION=$version" installer\setup.nsi
    if ($LASTEXITCODE) { throw 'NSIS failed' }
    Copy-Item target\release\exifrinse.exe "dist\ExifRinse-$version-portable.exe"

    # Plain line feeds: sha256sum rejects Windows line endings.
    $sums = Get-ChildItem dist\*.exe |
        ForEach-Object { "$((Get-FileHash $_).Hash.ToLower())  $($_.Name)`n" }
    Set-Content dist\SHA256SUMS.txt -Value (-join $sums) -NoNewline
    Get-ChildItem dist | Select-Object Name, Length
} finally {
    Pop-Location
}
