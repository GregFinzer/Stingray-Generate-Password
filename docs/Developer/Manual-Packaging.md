# Manual Packaging and Store Submission

Flatpak and PortableApps.com packages are optional, manually built packages. They are not built, uploaded, or required by GitHub Actions. Build from the same Git tag as the release you intend to distribute. The scripts default to `artifacts/manual/`, independently of the automated release artifacts.

## Build a Flatpak on Windows (WSL 2)

Flatpak requires a Linux kernel and Linux build tools. Git Bash alone cannot build it. Use Ubuntu under Windows Subsystem for Linux 2, or a Linux VM if WSL's sandbox cannot run Flatpak. On a native Linux desktop, skip the WSL installation.

### One-time installation

1. Open an administrator PowerShell window on Windows 10/11. Follow Microsoft's [WSL installation guide](https://learn.microsoft.com/windows/wsl/install).

    ```powershell
    wsl --install -d Ubuntu-24.04
    ```

2. Restart if requested, launch Ubuntu and create your Linux user. In Windows PowerShell, verify that the distribution is using WSL version 2 with `wsl -l -v`. If it is version 1, convert it using `wsl --set-version Ubuntu-24.04 2` (use your actual distribution name).

3. In the Ubuntu Bash terminal:

    ```bash
    sudo apt update
    sudo apt install -y git curl ca-certificates build-essential flatpak flatpak-builder
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
    source "$HOME/.cargo/env"
    ```

    Rust is used to vendor the locked dependencies. The script installs the Flathub remote and the required GNOME SDK and Rust extension in the user Flatpak installation. Allow several GB of disk space.

### Build and test

Use a checkout on the WSL Linux filesystem (not a Windows-mounted folder) for best compatibility. Replace `RELEASE_TAG` with the matching GitHub release tag, after the manual-packaging changes have been merged.

```bash
cd ~
git clone https://github.com/GregFinzer/Stingray-Generate-Password.git
cd Stingray-Generate-Password
git fetch --tags
git checkout RELEASE_TAG
bash packaging/build-flatpak.sh
```

To write the bundle directly to your Windows Downloads folder, replace `YOUR_WINDOWS_USERNAME` and run:

```bash
bash packaging/build-flatpak.sh --output-dir "/mnt/c/Users/YOUR_WINDOWS_USERNAME/Downloads"
```

For subsequent builds, update the checkout rather than cloning again. The script builds the WSL host architecture (x86_64 on an Intel/AMD PC, arm64 on an ARM64 PC) and prints a SHA-256 checksum. A different CPU architecture requires a matching Linux environment; Flathub itself normally builds both.

Output: `artifacts/manual/Stingray-Generate-Password-Linux-x86_64.flatpak` (or `arm64`), unless an output directory was specified. From Ubuntu, `explorer.exe .` opens the current folder in Windows Explorer.

Test on a Linux desktop with Flathub configured, or on WSL 2 with WSLg if its Flatpak sandbox and graphical environment work:

```bash
flatpak remote-add --user --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
flatpak install --user ./artifacts/manual/Stingray-Generate-Password-Linux-x86_64.flatpak
flatpak run io.github.GregFinzer.StingrayGeneratePassword
```

Select the matching architecture and bundle path. Verify generation, checking, clipboard, theme and settings persistence. If WSL fails with a namespace, bubblewrap, filesystem or display error, use a Linux VM or a native Linux desktop (including Kubuntu); do not disable sandbox security to force the build.

## Build the PortableApps.com installer on Windows

### One-time installation

1. Install PowerShell 7 ([Microsoft instructions](https://learn.microsoft.com/en-us/powershell/scripting/install/installing-powershell-on-windows)), Rust with the stable MSVC toolchain, and Visual Studio Build Tools with the C++ desktop workload and Windows SDK. Include the ARM64 MSVC tools if building arm64. See [Environment Setup](Environment-Setup.md).
2. Download the [PortableApps.com Launcher](https://portableapps.com/apps/development/portableapps.com_launcher) and [PortableApps.com Installer](https://portableapps.com/apps/development/portableapps.com_installer) using your Windows browser. The developer page lists the current versions ([Development](https://portableapps.com/development)). As of December 29, 2026 these are Launcher 2.2.9 and Installer 3.9.27.
3. Verify each downloaded installer against the SHA-256 on its official download page before running it. For the versions above, run in PowerShell 7:

    ```powershell
    Get-FileHash "$HOME/Downloads/PortableApps.comLauncher_2.2.9.paf.exe" -Algorithm SHA256
    Get-FileHash "$HOME/Downloads/PortableApps.comInstaller_3.9.27.paf.exe" -Algorithm SHA256
    ```

    | Tool | SHA-256 |
    | --- | --- |
    | Launcher 2.2.9 | `7bc93e47b885d5e953fa2082a2e65169ae98128026ac4d747f774a23bd01345b` |
    | Installer 3.9.27 | `63a29748b33968a8ef8c94763bfe0faae30a78f0052ae3043421c138f00e372e` |

    If the official versions change, use the latest official tools and their published checksums instead.

4. Create a common tools directory. Run each downloaded installer interactively and choose the corresponding location. The two installers must finish successfully before running the build script.

    ```powershell
    $tools = Join-Path $env:LOCALAPPDATA StingrayPackagingTools
    New-Item -ItemType Directory -Force $tools
    Write-Host $tools
    ```

    The final folder structure must be:

    ```text
    StingrayPackagingTools/
      PortableApps.comLauncher/
        PortableApps.comLauncherGenerator.exe
      PortableApps.comInstaller/
        PortableApps.comInstaller.exe
    ```

    The full installed tool directories must be present, not just the EXEs. Some installers append a directory automatically; check the actual paths. A different common location can be supplied using `-ToolsDirectory`.

### Build the package

Open PowerShell 7 (not Windows PowerShell 5.1) in the Windows checkout of the release tag:

```powershell
./packaging/build-portableapps.ps1 -Architecture x86_64
```

For ARM64 (with the ARM64 compiler components installed):

```powershell
./packaging/build-portableapps.ps1 -Architecture arm64
```

The script builds the matching Rust executable, stages the PortableApps.com metadata and icons, runs the installed Launcher Generator and Installer, and prints the resulting file and SHA-256. Complete any visible tool wizard; there are no automated downloads or silent tool installations. If a generator fails, the staging directory shown by the script is retained for inspection. You can open either generator manually and select the displayed package folder.

To reuse a release executable you have already built for the same tag and architecture, add `-SkipBuild`. An optional `-OutputDirectory` selects a different destination.

Output: `artifacts/manual/Stingray-Generate-Password-Windows-x86_64.paf.exe` (or `arm64`). The two packages share the same application ID, so use the appropriate one on each machine, not both in the same PortableApps directory.

### Test and attach to GitHub Releases

1. Run the generated installer, select a new portable folder or a test PortableApps.com Platform installation, and launch `StingrayGeneratePasswordPortable.exe`. The computer must have WebView2.
2. Generate and check passwords, change the theme, close and restart, and move the portable folder to a different location or USB drive before reopening it. Confirm settings and logs remain under `Data` and that no application data is left behind outside the portable folder. Test upgrades and each architecture on matching Windows hardware.
3. Open [GitHub Releases](https://github.com/GregFinzer/Stingray-Generate-Password/releases), choose the matching version, and select **Edit release** (pencil icon). Attach the generated `.paf.exe` file(s) and save the release.
4. Publish a separate checksum for each manually attached file (or update the release checksum manifest yourself). The automated `SHA256SUMS` covers only the 12 automated release files.

## Submit to Flathub

Flathub builds applications from source using a manifest; it does **not** accept the locally built `.flatpak` bundle as a submission.

**Important: read [Flathub's generative AI policy](https://docs.flathub.org/docs/for-app-authors/requirements#generative-ai-policy) first.** Stingray is AI-assisted, and the existing repository manifest was AI-assisted. Flathub requires disclosure of generated material and its extent, prohibits AI-assisted Flathub manifests, and requires human-authored submission PRs and review interactions. You must author a new submission manifest and all submission interactions yourself. The local manifest is only for building/testing your own bundle, not a Flathub submission. Approval is discretionary.

1. Review the [requirements](https://docs.flathub.org/docs/for-app-authors/requirements), [metadata and quality guidelines](https://docs.flathub.org/docs/for-app-authors/metainfo-guidelines/quality-guidelines), and [submission guide](https://docs.flathub.org/docs/for-app-authors/submission). Verify the app ID, supported runtime, AppStream metadata, license, icons, screenshots and sandbox permissions.
2. Independently author a manifest named for your application ID, referencing a fixed public Git release/commit and its dependencies by verifiable sources. For the Rust dependencies, consult the official [flatpak-cargo-generator](https://github.com/flatpak/flatpak-builder-tools/tree/master/cargo) instructions for generating an offline dependency manifest from `Cargo.lock`. Do not include vendor source trees, source archives or compiled executables in the submission repository.
3. Build, run and lint your human-authored submission manifest, following the official submission guide. Install `org.flatpak.Builder` from Flathub and use its `flathub-build` and `flatpak-builder-lint` commands. Test both architectures where possible and review the permissions.
4. In GitHub, fork [flathub/flathub](https://github.com/flathub/flathub), including the `new-pr` branch (uncheck the option to copy only the default branch). Clone your fork, branch from `new-pr`, and add only the required submission files at the root.
5. Personally commit and push your submission branch, then open a pull request using the GitHub web interface against Flathub's **new-pr** branch, not its default branch. Complete its template yourself, including the required AI disclosure. Enable GitHub two-factor authentication.
6. Respond to reviewers personally and request a test build as directed by the submission guide. If approved, Flathub creates the application repository and invites you to maintain it. Accept the invitation and follow the [maintenance](https://docs.flathub.org/docs/for-app-authors/maintenance) and [verification](https://docs.flathub.org/docs/for-app-authors/verification) guides for subsequent releases.

## Submit to PortableApps.com

1. Review the current [PortableApps.com Format Specification](https://portableapps.com/development/portableapps.com_format), [Launcher Manual](https://portableapps.com/manuals/PortableApps.comLauncher/) and [development resources](https://portableapps.com/development). Use the latest tools and make any changes needed to meet the current format, portability, licensing and architecture requirements. Ask the team whether a combined multi-architecture installer is needed for the official directory.
2. Complete the local testing checklist above and publish the tested installer, its checksum, the MIT license and matching source tag on GitHub.
3. Create a PortableApps.com account using its [registration page](https://portableapps.com/user/register). Post a Development Test topic in the [Portable App Development forum](https://portableapps.com/forums/development/portable_app_development) following its guidelines. Include the application name and version, description, source and installer download links, checksum, license, architecture, WebView2 requirement, and your testing results. Do not describe the package as officially approved.
4. As the original publisher, you can also contact the [PortableApps.com team](https://portableapps.com/about/contact) about official distribution. Follow their instructions on packaging, testing, signing, and listing. See their [Test Releases](https://portableapps.com/development/test) page and [official-release readiness discussion](https://portableapps.com/node/11772).
5. Address feedback and test any revised builds. The PortableApps.com team decides whether and when to list a package in the official directory; attaching a GitHub release file does not automatically submit it or guarantee acceptance.
