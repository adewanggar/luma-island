$ErrorActionPreference = 'Stop'
$localCargo = Join-Path $PSScriptRoot 'tools\rust\cargo\bin\cargo.exe'
if (Test-Path -LiteralPath $localCargo) {
    $env:CARGO_HOME = Join-Path $PSScriptRoot 'tools\rust\cargo'
    $env:RUSTUP_HOME = Join-Path $PSScriptRoot 'tools\rust\rustup'
    $cargo = $localCargo
} else { $cargo = (Get-Command cargo.exe -ErrorAction Stop).Source }
Push-Location $PSScriptRoot
$previousData = $env:LUMA_DATA
$fixture = $null
try {
    & $cargo test --locked
    if ($LASTEXITCODE -ne 0) { throw 'Rust model tests failed' }
    & ./build.ps1
    $app = Join-Path $PSScriptRoot 'dist\Luma\Luma.exe'
    $root = Join-Path $PSScriptRoot ('analysis\luma-verification-' + [Guid]::NewGuid().ToString('N'))
    $env:LUMA_DATA = Join-Path $root 'ui'
    New-Item -ItemType Directory -Force $env:LUMA_DATA | Out-Null
    $ui = Start-Process -FilePath $app -ArgumentList '--ui-test' -PassThru -WindowStyle Hidden -RedirectStandardError (Join-Path $env:LUMA_DATA 'stderr.txt')
    if (-not $ui.WaitForExit(20000) -or $ui.ExitCode -ne 0) {
        Get-Content (Join-Path $env:LUMA_DATA 'stderr.txt') -ErrorAction SilentlyContinue
        throw "UI tests failed: $root"
    }
    Get-Content (Join-Path $env:LUMA_DATA 'ui-test-results.txt')
    & python (Join-Path $PSScriptRoot 'analysis\native_ui_probe.py') $app (Join-Path $root 'controls')
    if ($LASTEXITCODE -ne 0) { throw 'Native controls failed' }
    & python (Join-Path $PSScriptRoot 'analysis\native_daily_probe.py') $app (Join-Path $root 'daily')
    if ($LASTEXITCODE -ne 0) { throw 'Native Daily Overview failed' }
    & python (Join-Path $PSScriptRoot 'analysis\native_shelf_probe.py') $app (Join-Path $root 'shelf')
    if ($LASTEXITCODE -ne 0) { throw 'Shelf picker hover recovery failed' }
    & python (Join-Path $PSScriptRoot 'analysis\native_startup_probe.py') $app (Join-Path $root 'startup')
    if ($LASTEXITCODE -ne 0) { throw 'Startup greeting failed' }
    & python (Join-Path $PSScriptRoot 'analysis\native_browser_probe.py') $app (Join-Path $root 'browser')
    if ($LASTEXITCODE -ne 0) { throw 'Browser foreground behavior failed' }
    & python (Join-Path $PSScriptRoot 'analysis\native_settings_probe.py') $app (Join-Path $root 'settings')
    if ($LASTEXITCODE -ne 0) { throw 'Settings integration failed' }
    & python (Join-Path $PSScriptRoot 'analysis\native_launcher_probe.py') $app (Join-Path $root 'launcher-native')
    if ($LASTEXITCODE -ne 0) { throw 'Launcher controls failed' }
    & python (Join-Path $PSScriptRoot 'analysis\native_widgets_probe.py') $app (Join-Path $root 'widgets-native')
    if ($LASTEXITCODE -ne 0) { throw 'Widget marketplace controls failed' }
    foreach ($mode in @('clipboard','capture','context','launcher','activity','monitor','mixer','shelf-drag')) {
        $env:LUMA_DATA = Join-Path $root ($mode + '-integration')
        New-Item -ItemType Directory -Force $env:LUMA_DATA | Out-Null
        $integration = Start-Process -FilePath $app -ArgumentList ('--' + $mode + '-test') -PassThru -WindowStyle Hidden -RedirectStandardError (Join-Path $env:LUMA_DATA 'stderr.txt')
        $integrationTimeout = if ($mode -eq 'activity') { 45000 } else { 35000 }
        if (-not $integration.WaitForExit($integrationTimeout) -or $integration.ExitCode -ne 0) {
            Get-Content (Join-Path $env:LUMA_DATA 'stderr.txt') -ErrorAction SilentlyContinue
            throw "$mode integration failed: $root"
        }
        Get-Content (Join-Path $env:LUMA_DATA ($mode + '-test-results.txt'))
    }
    $fixtureData = Join-Path $root 'fixture'
    $env:LUMA_DATA = $fixtureData
    $fixture = Start-Process -FilePath $app -ArgumentList '--media-fixture' -PassThru -WindowStyle Hidden
    $deadline = (Get-Date).AddSeconds(20)
    while (-not (Test-Path (Join-Path $fixtureData 'ready.txt'))) {
        if ($fixture.HasExited -or (Get-Date) -gt $deadline) { throw 'Media fixture did not start' }
        Start-Sleep -Milliseconds 200
    }
    $env:LUMA_DATA = Join-Path $root 'media'
    $media = Start-Process -FilePath $app -ArgumentList '--media-check' -PassThru -WindowStyle Hidden
    if (-not $media.WaitForExit(30000) -or $media.ExitCode -ne 0) { throw "Media tests failed: $root" }
    Get-Content (Join-Path $env:LUMA_DATA 'media-test-results.txt')
    Set-Content -LiteralPath (Join-Path $PSScriptRoot 'analysis\luma-latest-verification.txt') -Value $root
    Write-Output "Verification artifacts: $root"
} finally {
    if ($fixture -and -not $fixture.HasExited) { Stop-Process -Id $fixture.Id }
    $env:LUMA_DATA = $previousData
    Pop-Location
}
