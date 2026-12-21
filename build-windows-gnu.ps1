# The GNU target loads WebView2Loader.dll dynamically.
[CmdletBinding()]
param([switch]$Release)

$ErrorActionPreference = 'Stop'
Push-Location $PSScriptRoot
try {
    $profile = if ($Release) { 'release' } else { 'debug' }
    $arguments = @('build', '--locked')
    if ($Release) { $arguments += '--release' }
    & cargo @arguments
    if ($LASTEXITCODE -ne 0) { throw 'Cargo build failed.' }

    $metadata = cargo metadata --no-deps --format-version 1 | ConvertFrom-Json
    $output = Join-Path $metadata.target_directory $profile
    $build = Join-Path $output 'build'
    $loader = Get-ChildItem -Path $build -Recurse -File -Filter WebView2Loader.dll |
        Where-Object { $_.Directory.Name -eq 'x64' -and $_.FullName -like '*webview2-com-sys*' } |
        Sort-Object LastWriteTime -Descending |
        Select-Object -First 1
    if (-not $loader) { throw 'Cannot locate the x64 WebView2 loader in the Cargo build output.' }
    Copy-Item -LiteralPath $loader.FullName -Destination $output -Force
} finally {
    Pop-Location
}
