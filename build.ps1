param([switch]$Installer)
$ErrorActionPreference = 'Stop'
$localCargo = Join-Path $PSScriptRoot 'tools\rust\cargo\bin\cargo.exe'
if (Test-Path -LiteralPath $localCargo) {
    $env:CARGO_HOME = Join-Path $PSScriptRoot 'tools\rust\cargo'
    $env:RUSTUP_HOME = Join-Path $PSScriptRoot 'tools\rust\rustup'
    $cargo = $localCargo
} else { $cargo = (Get-Command cargo.exe -ErrorAction Stop).Source }
Push-Location $PSScriptRoot
try {
    & $cargo build --release --locked
    if ($LASTEXITCODE -ne 0) { throw 'Rust build failed' }
    $output = Join-Path $PSScriptRoot 'dist\Luma'
    New-Item -ItemType Directory -Force $output | Out-Null
    $sourceExe = Join-Path $PSScriptRoot 'target\release\Luma.exe'
    $outputExe = Join-Path $output 'Luma.exe'
    if (-not (Test-Path -LiteralPath $outputExe) -or
        (Get-FileHash -LiteralPath $sourceExe).Hash -ne (Get-FileHash -LiteralPath $outputExe).Hash) {
        Copy-Item -LiteralPath $sourceExe -Destination $outputExe
    }
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'README.md') -Destination (Join-Path $output 'README.md')
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'WIDGETS.md') -Destination (Join-Path $output 'WIDGETS.md')
    $widgetExamples = Join-Path $output 'widget-examples'
    New-Item -ItemType Directory -Force $widgetExamples | Out-Null
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'widget-examples\my-links.luma-widget.json') -Destination (Join-Path $widgetExamples 'my-links.luma-widget.json')
    if ($Installer) {
        $compiler = Join-Path $PSScriptRoot 'tools\innosetup\tools\ISCC.exe'
        if (-not (Test-Path -LiteralPath $compiler)) { $compiler = (Get-Command ISCC.exe -ErrorAction Stop).Source }
        # Build into a fresh directory so a failed resource update cannot replace the last installer.
        $packageStage = Join-Path $PSScriptRoot ('analysis\luma-package-' + [Guid]::NewGuid().ToString('N'))
        New-Item -ItemType Directory -Path $packageStage | Out-Null
        & $compiler /Q ("/O" + $packageStage) (Join-Path $PSScriptRoot 'installer\Luma.iss')
        if ($LASTEXITCODE -ne 0) { throw 'Installer compilation failed' }
        Copy-Item -LiteralPath (Join-Path $packageStage 'LumaSetup.exe') -Destination (Join-Path $PSScriptRoot 'dist\LumaSetup.exe')
    }
} finally { Pop-Location }
