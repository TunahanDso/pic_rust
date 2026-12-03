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
    Copy-Item lessons dist -Recurse -Force
    Copy-Item docs dist/docs -Recurse -Force
    $version = (cargo metadata --no-deps --format-version 1 | ConvertFrom-Json).packages[0].version
    Compress-Archive -Path dist/RSCode.exe,dist/README.md,dist/docs,dist/lessons -DestinationPath "dist/RSCode-v$version-windows.zip" -Force
    Write-Host "Portable EXE: $PSScriptRoot\dist\RSCode.exe"
} finally { Pop-Location }
