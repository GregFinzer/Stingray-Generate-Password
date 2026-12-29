[CmdletBinding(DefaultParameterSetName = "Build")]
param(
    [Parameter(Mandatory, ParameterSetName = "Build")][ValidateSet("x86_64", "arm64")][string]$Architecture,
    [Parameter(Mandatory, ParameterSetName = "Download")][switch]$DownloadToolsOnly,
    [string]$ToolsDirectory = "$PSScriptRoot/../target/portableapps-tools"
)
$ErrorActionPreference = "Stop"
Set-Location "$PSScriptRoot/.."
$root = (Get-Location).Path
if (!$DownloadToolsOnly) {
    $version = [regex]::Match((Get-Content Cargo.toml -Raw), '(?m)^version = "([^"]+)"').Groups[1].Value
    if (!$version) { throw "Missing Cargo package version" }
    $triple = if ($Architecture -eq "arm64") { "aarch64-pc-windows-msvc" } else { "x86_64-pc-windows-msvc" }
    $binary = "$root/target/$triple/release/stingray-generate-password.exe"
    if (!(Test-Path $binary)) { throw "Build $triple with packaging/build-releases.sh first." }
}
$tools = New-Item -ItemType Directory -Force $ToolsDirectory

function Get-SourceForgeDirectLink($mirrorPage, $releasePage, $relativePath) {
    # The "Problems Downloading?" dialog exposes a fresh, tokenized direct link.
    # Request HTML here deliberately; do not execute or trust anything from the page.
    $response = Invoke-WebRequest -Uri $mirrorPage -TimeoutSec 30 -Headers @{
        'X-Requested-With' = 'XMLHttpRequest'
        'Referer' = $releasePage
    }
    $prefix = "https://downloads.sourceforge.net/$relativePath"
    foreach ($match in [regex]::Matches($response.Content, '(?i)\bhref\s*=\s*["''](?<url>[^"'']+)["'']')) {
        $candidate = [System.Net.WebUtility]::HtmlDecode($match.Groups['url'].Value)
        if ($candidate.StartsWith("${prefix}?", [StringComparison]::Ordinal) -and
            ([uri]$candidate).Query -match '(?:\?|&)ts=.+') {
            return $candidate
        }
    }
    throw "SourceForge did not provide a direct link for the expected release"
}

function Get-VerifiedTool($name, $version, $directory, $sha256) {
    $filename = "${name}_$version.paf.exe"
    $download = Join-Path $tools.FullName $filename
    $partial = "$download.partial"
    $relativePath = "project/portableapps/$directory/$filename"
    $releasePage = "https://sourceforge.net/projects/portableapps/files/$directory/$filename/download"
    $mirrorPage = "https://sourceforge.net/settings/mirror_choices?projectname=portableapps&filename=$directory/$filename&selected=pilotfiber"
    $urls = @(
        "https://downloads.sourceforge.net/$relativePath",
        $releasePage,
        $mirrorPage,
        "https://master.dl.sourceforge.net/$relativePath",
        "https://pilotfiber.dl.sourceforge.net/$relativePath",
        "https://netix.dl.sourceforge.net/$relativePath"
    )
    # Verify the exact published release, not a certificate subject or a mirror's response.
    $verified = (Test-Path -LiteralPath $download -PathType Leaf) -and
        ((Get-FileHash -LiteralPath $download -Algorithm SHA256).Hash -eq $sha256)
    if (!$verified) {
        # Hosted Windows runners contain both the system and Git copies of curl.exe.
        # Select a single executable rather than expanding all matching .Source paths.
        $curlName = if ($IsWindows) { "curl.exe" } else { "curl" }
        $curl = (Get-Command -Name $curlName -CommandType Application | Select-Object -First 1).Source
        if (!$curl) { throw "Could not locate $curlName" }
        Write-Host "Using curl executable: $curl"
        foreach ($url in $urls) {
            try {
                Write-Host "Downloading $filename from $url"
                $downloadUrl = $url
                $refererArgs = @()
                if ($url -eq $mirrorPage) {
                    $downloadUrl = Get-SourceForgeDirectLink $mirrorPage $releasePage $relativePath
                    $refererArgs = @('--referer', $releasePage)
                    Write-Host "Following the fresh SourceForge direct-download link"
                }
                # SourceForge returns an HTML interstitial to browser-like user agents (PowerShell #24425).
                # Use curl's normal command-line user agent and follow HTTPS redirects.
                $transfer = & $curl --disable --fail --location --silent --show-error `
                    --proto '=https' --proto-redir '=https' --max-redirs 10 `
                    --connect-timeout 20 --max-time 120 --output $partial `
                    --write-out 'HTTP %{http_code}; content type %{content_type}; %{size_download} bytes' @refererArgs $downloadUrl
                $curlExit = $LASTEXITCODE
                Write-Host $transfer
                if ($curlExit -ne 0) { throw "curl exited with code $curlExit" }
                $actualHash = (Get-FileHash -LiteralPath $partial -Algorithm SHA256).Hash
                if ($actualHash -ne $sha256) {
                    throw "SHA-256 mismatch: expected $sha256, received $actualHash"
                }
                Move-Item -LiteralPath $partial -Destination $download -Force
                $verified = $true
                break
            } catch {
                Write-Warning "Download verification failed for ${url}: $_"
            } finally {
                Remove-Item -LiteralPath $partial -Force -ErrorAction SilentlyContinue
            }
        }
    }
    if (!$verified) { throw "Unable to obtain a SHA-256-verified copy of $filename" }
    Write-Host "Verified SHA-256 for $filename"
    return $download
}

function Install-Tool($download, $executable) {
    # Install from the verified archive every time instead of trusting a stale tool executable.
    $name = (Get-Item -LiteralPath $download).Name -replace '\.paf\.exe$', ''
    $destination = Join-Path $tools.FullName $name
    $exe = Join-Path $destination $executable
    if (Test-Path -LiteralPath $destination) {
        Remove-Item -LiteralPath $destination -Recurse -Force
    }
    $process = Start-Process -FilePath $download -ArgumentList "/S /D=$destination" -Wait -PassThru
    if ($process.ExitCode -ne 0 -or !(Test-Path -LiteralPath $exe -PathType Leaf)) { throw "Failed to install $name (exit code $($process.ExitCode))" }
    return $exe
}
# SHA-256 values published on the corresponding PortableApps.com SourceForge download pages.
$launcherDownload = Get-VerifiedTool "PortableApps.comLauncher" "2.2.9" "PortableApps.com%20Launcher" "7bc93e47b885d5e953fa2082a2e65169ae98128026ac4d747f774a23bd01345b"
$installerDownload = Get-VerifiedTool "PortableApps.comInstaller" "3.9.26" "PortableApps.com%20Installer" "819cf1edd6203255804125849ef2444e431624c42d9d44daff2cb135ba3f26aa"
if ($DownloadToolsOnly) { return }
$launcher = Install-Tool $launcherDownload "PortableApps.comLauncherGenerator.exe"
$installer = Install-Tool $installerDownload "PortableApps.comInstaller.exe"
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
