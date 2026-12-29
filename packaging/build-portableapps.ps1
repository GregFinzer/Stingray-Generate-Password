param(
    [Parameter(Mandatory)][ValidateSet("x86_64", "arm64")][string]$Architecture,
    [string]$ToolsDirectory = "$PSScriptRoot/../target/portableapps-tools"
)
$ErrorActionPreference = "Stop"
Set-Location "$PSScriptRoot/.."
$root = (Get-Location).Path
$version = [regex]::Match((Get-Content Cargo.toml -Raw), '(?m)^version = "([^"]+)"').Groups[1].Value
if (!$version) { throw "Missing Cargo package version" }
$triple = if ($Architecture -eq "arm64") { "aarch64-pc-windows-msvc" } else { "x86_64-pc-windows-msvc" }
$binary = "$root/target/$triple/release/stingray-generate-password.exe"
if (!(Test-Path $binary)) { throw "Build $triple with packaging/build-releases.sh first." }
$tools = New-Item -ItemType Directory -Force $ToolsDirectory
function Install-Tool($name, $version, $directory, $executable) {
    $destination = Join-Path $tools.FullName $name
    $exe = Join-Path $destination $executable
    if (!(Test-Path $exe)) {
        $download = Join-Path $tools.FullName "${name}_$version.paf.exe"
        $url = "https://downloads.sourceforge.net/project/portableapps/$directory/${name}_$version.paf.exe"
        Invoke-WebRequest -Uri $url -OutFile $download
        $signature = Get-AuthenticodeSignature $download
        if ($signature.Status -ne "Valid" -or
            $signature.SignerCertificate.Subject -notmatch "Rare Ideas|PortableApps") {
            throw "Invalid or unexpected publisher signature for $download"
        }
        $process = Start-Process -FilePath $download -ArgumentList "/S /D=$destination" -Wait -PassThru
        if ($process.ExitCode -ne 0 -or !(Test-Path $exe)) { throw "Failed to install $name" }
    }
    return $exe
}
$launcher = Install-Tool "PortableApps.comLauncher" "2.2.9" "PortableApps.com%20Launcher" "PortableApps.comLauncherGenerator.exe"
$installer = Install-Tool "PortableApps.comInstaller" "3.9.26" "PortableApps.com%20Installer" "PortableApps.comInstaller.exe"
$work = Join-Path ([System.IO.Path]::GetTempPath()) ("stingray-paf-" + [guid]::NewGuid())
$app = Join-Path $work "StingrayGeneratePasswordPortable"
try {
    $info = "$app/App/AppInfo"
    New-Item -ItemType Directory -Force "$info/Launcher", "$app/App/StingrayGeneratePassword", "$app/Data", "$app/Other/Source" | Out-Null
    Copy-Item $binary "$app/App/StingrayGeneratePassword/"
    Copy-Item LICENSE "$app/Other/Source/LICENSE"
    @"
Application source: https://github.com/GregFinzer/Stingray-Generate-Password
PortableApps.com Launcher 2.2.9 source: https://github.com/PortableApps/Launcher
PortableApps.com Installer 3.9.26 source and packages: https://sourceforge.net/projects/portableapps/files/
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
    $process = Start-Process -FilePath $launcher -ArgumentList "`"$app`"" -Wait -PassThru
    if ($process.ExitCode -ne 0 -or !(Test-Path "$app/StingrayGeneratePasswordPortable.exe")) { throw "Launcher generation failed" }
    $process = Start-Process -FilePath $installer -ArgumentList "`"$app`"" -Wait -PassThru
    $packages = @(Get-ChildItem $work -Filter "*.paf.exe")
    if ($process.ExitCode -ne 0 -or $packages.Count -ne 1 -or !$packages[0].Length) { throw "PortableApps installer generation failed" }
    New-Item -ItemType Directory -Force "$root/artifacts" | Out-Null
    Move-Item $packages[0].FullName "$root/artifacts/Stingray-Generate-Password-Windows-$Architecture.paf.exe" -Force
} finally {
    Remove-Item $work -Recurse -Force
}
