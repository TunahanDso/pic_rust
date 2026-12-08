# Exercise the shipped launcher with this build in an isolated, offline cache.
$ErrorActionPreference = 'Stop'
$root = Join-Path $env:RUNNER_TEMP ("trs-launch-" + [guid]::NewGuid())
$exe = Join-Path $root 'Tunix\RSCode\1\RSCode.exe'
try {
    $cache = Split-Path $exe
    New-Item -ItemType Directory -Path $cache -Force | Out-Null
    Expand-Archive -LiteralPath "RSCode-v$env:RS_CODE_VERSION-windows.zip" -DestinationPath $cache
    $manifest = Get-Content (Join-Path $cache 'package-manifest.json') -Raw | ConvertFrom-Json
    if ($manifest.source_commit -ne $env:GITHUB_SHA) { throw 'Wrong packaged revision' }
    $env:LOCALAPPDATA = $root
    $env:APPDATA = $root
    $env:HTTPS_PROXY = 'http://127.0.0.1:1'
    $env:NO_PROXY = ''
    & ./launcher/TunixLauncher.exe
    if ($LASTEXITCODE -ne 0) { throw "Launcher exit $LASTEXITCODE" }
    $deadline = [DateTime]::UtcNow.AddSeconds(40)
    do {
        $app = Get-Process -Name RSCode -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $exe } | Select-Object -First 1
        if ($app -and $app.MainWindowHandle -ne 0 -and $app.MainWindowTitle -eq "Tunix RS Code $env:RS_CODE_VERSION" -and $app.Responding) {
            Write-Output "Launcher opened $($app.MainWindowTitle) from $exe at $env:GITHUB_SHA"
            return
        }
        Start-Sleep -Milliseconds 300
    } while ([DateTime]::UtcNow -lt $deadline)
    Get-Process -Name RSCode -ErrorAction SilentlyContinue |
        Select-Object Id, Path, MainWindowTitle, MainWindowHandle, Responding | Out-Host
    # Record the native renderer error if the child exited before creating a window.
    $diagnostics = Join-Path $root 'startup-error.txt'
    $probe = Start-Process -FilePath $exe -PassThru -RedirectStandardError $diagnostics
    if ($probe.WaitForExit(5000)) { Write-Host "Direct startup exit: $($probe.ExitCode)" }
    Get-Content $diagnostics -ErrorAction SilentlyContinue | Out-Host
    throw "Packaged IDE did not open a responsive versioned window."
} finally {
    Get-Process -Name RSCode -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $exe } | Stop-Process -Force
    Remove-Item -Recurse -Force $root -ErrorAction SilentlyContinue
}
