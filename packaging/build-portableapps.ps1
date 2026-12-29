[CmdletBinding()]
param(
    [ValidateSet("x86_64", "arm64")][string]$Architecture = "x86_64",
    [string]$ToolsDirectory = "$env:LOCALAPPDATA/StingrayPackagingTools",
    [string]$OutputDirectory = "$PSScriptRoot/../artifacts/manual",
    [switch]$SkipBuild
)
$ErrorActionPreference = "Stop"
if (!$IsWindows) { throw "Run this script in PowerShell 7 on Windows." }
$root = (Resolve-Path "$PSScriptRoot/..").Path
$tools = [System.IO.Path]::GetFullPath($ToolsDirectory)
$output = [System.IO.Path]::GetFullPath($OutputDirectory)
$launcher = Join-Path $tools "PortableApps.comLauncher/PortableApps.comLauncherGenerator.exe"
$installer = Join-Path $tools "PortableApps.comInstaller/PortableApps.comInstaller.exe"
foreach ($tool in @($launcher, $installer)) {
    if (!(Test-Path -LiteralPath $tool -PathType Leaf)) {
        throw "Tool not found: $tool. Install both official PortableApps.com tools interactively before running this script; see docs/Developer/Manual-Packaging.md."
    }
}

Push-Location $root
try {
    $version = [regex]::Match((Get-Content Cargo.toml -Raw), '(?m)^version = "(\d+\.\d+\.\d+)"').Groups[1].Value
    if (!$version) { throw "Missing three-part Cargo package version" }
    $triple = if ($Architecture -eq "arm64") { "aarch64-pc-windows-msvc" } else { "x86_64-pc-windows-msvc" }
    $binary = "$root/target/$triple/release/stingray-generate-password.exe"
    if (!$SkipBuild) {
        Write-Host "Building $triple"
        rustup target add $triple
        if ($LASTEXITCODE -ne 0) { throw "rustup target add failed (exit $LASTEXITCODE)" }
        cargo build --locked --release --target $triple --target-dir target
        if ($LASTEXITCODE -ne 0) { throw "Cargo build failed (exit $LASTEXITCODE)" }
    }
    if (!(Test-Path -LiteralPath $binary -PathType Leaf)) { throw "Missing release executable: $binary" }

    # Keep the staging directory if a visible wizard fails, so it can be inspected or retried.
    $work = Join-Path ([System.IO.Path]::GetTempPath()) ("stingray-paf-" + [guid]::NewGuid())
    $app = Join-Path $work "StingrayGeneratePasswordPortable"
    $info = "$app/App/AppInfo"
    New-Item -ItemType Directory -Force "$info/Launcher", "$app/App/StingrayGeneratePassword", "$app/Data", "$app/Other/Source" | Out-Null
    Write-Host "Staging package in $app"
    Copy-Item $binary "$app/App/StingrayGeneratePassword/"
    Copy-Item LICENSE "$app/Other/Source/LICENSE"
    @"
Application source: https://github.com/GregFinzer/Stingray-Generate-Password
PortableApps.com Launcher source: https://github.com/PortableApps/Launcher
PortableApps.com Installer source and packages: https://sourceforge.net/projects/portableapps/files/
"@ | Set-Content "$app/Other/Source/Source.txt" -Encoding ascii
    Copy-Item packaging/portableapps/help.html "$app/help.html"
    Copy-Item packaging/portableapps/appicon* "$info/"
    Copy-Item packaging/portableapps/StingrayGeneratePasswordPortable.ini "$info/Launcher/"
    (Get-Content packaging/portableapps/appinfo.ini -Raw).Replace("@PACKAGE_VERSION@", "$version.0").Replace("@VERSION@", $version) |
        Set-Content "$info/appinfo.ini" -Encoding ascii
    foreach ($tool in @($launcher, $installer)) {
        $source = Join-Path (Split-Path $tool) "Other/Source"
        if (Test-Path $source) {
            $sourceName = (Get-Item $tool).BaseName
            Copy-Item $source "$app/Other/Source/$sourceName" -Recurse
        }
    }

    Write-Host "Generating the portable launcher. Complete any visible wizard before continuing."
    $process = Start-Process -FilePath $launcher -ArgumentList "`"$app`"" -Wait -PassThru
    if ($process.ExitCode -ne 0 -or !(Test-Path "$app/StingrayGeneratePasswordPortable.exe")) {
        throw "Launcher generation failed (exit $($process.ExitCode)). Staging retained at $app"
    }
    Write-Host "Generating the PortableApps installer. Complete any visible wizard before continuing."
    $process = Start-Process -FilePath $installer -ArgumentList "`"$app`"" -Wait -PassThru
    $packages = @(Get-ChildItem -LiteralPath $work -Filter "*.paf.exe" -File)
    if ($process.ExitCode -ne 0 -or $packages.Count -ne 1 -or !$packages[0].Length) {
        throw "PortableApps installer generation failed (exit $($process.ExitCode)). Staging retained at $app"
    }
    New-Item -ItemType Directory -Force $output | Out-Null
    $artifact = Join-Path $output "Stingray-Generate-Password-Windows-$Architecture.paf.exe"
    Move-Item -LiteralPath $packages[0].FullName -Destination $artifact -Force
    Get-FileHash -LiteralPath $artifact -Algorithm SHA256 | Format-List
    Write-Host "Created $artifact"
    Remove-Item -LiteralPath $work -Recurse -Force
} finally {
    Pop-Location
}
