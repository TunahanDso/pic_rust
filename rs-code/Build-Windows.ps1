$ErrorActionPreference = 'Stop'
Push-Location $PSScriptRoot
try {
    cargo test
    if ($LASTEXITCODE -ne 0) { throw 'RS Code tests failed.' }
    cargo build --release
    if ($LASTEXITCODE -ne 0) { throw 'RS Code release build failed.' }
    New-Item -ItemType Directory -Force dist | Out-Null
    Copy-Item target/release/rs-code.exe dist/RSCode.exe -Force
    Copy-Item README.md dist/README.md -Force
    New-Item -ItemType Directory -Force dist/docs | Out-Null
    Copy-Item docs/* dist/docs -Recurse -Force
    New-Item -ItemType Directory -Force dist/docs/encyclopedia | Out-Null
    Copy-Item ../docs/encyclopedia/* dist/docs/encyclopedia -Recurse -Force
    $version = (cargo metadata --no-deps --format-version 1 | ConvertFrom-Json).packages[0].version
    Compress-Archive -Path dist/RSCode.exe,dist/README.md,dist/docs -DestinationPath "dist/RSCode-v$version-windows.zip" -Force
    Write-Host "Portable EXE: $PSScriptRoot\dist\RSCode.exe"
} finally { Pop-Location }
