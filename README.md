# Stingray Generate Password

## Description

<table>
  <tr>
    <td width="180" valign="top">
      <img src="docs/images/Logo.png" alt="Stingray Generate Password logo" width="160">
    </td>
    <td valign="top">
      <p>Stingray Generate Password creates passwords locally on Windows, macOS and Linux. You can generate a batch or check an existing password against the same rules.</p>
      <p><strong>Readable Nonsense</strong> is the default word style. It combines consonants or consonant pairs with vowels to make words you can sound out, such as <code>Fritalo</code> and <code>Brenosu</code>. Each word has 3–16 letters, starts with a capital and may end in a consonant. The generator rejects words found in its bundled English or popular word lists. Choose how many words to combine and where to put digits and symbols.</p>
    </td>
  </tr>
</table>

## Pipelines

[Repository](https://github.com/GregFinzer/Stingray-Generate-Password) · [Releases](https://github.com/GregFinzer/Stingray-Generate-Password/releases)

[![Rust unit coverage](https://gregfinzer.github.io/Stingray-Generate-Password/coverage.svg)](https://github.com/GregFinzer/Stingray-Generate-Password/actions/workflows/coverage.yml?query=branch%3Amain+event%3Apush)
[![Publish documentation](https://github.com/GregFinzer/Stingray-Generate-Password/actions/workflows/documentation.yml/badge.svg?branch=main&event=workflow_run)](https://github.com/GregFinzer/Stingray-Generate-Password/actions/workflows/documentation.yml)
[![Build releases](https://github.com/GregFinzer/Stingray-Generate-Password/actions/workflows/build-releases.yml/badge.svg?branch=main&event=workflow_run)](https://github.com/GregFinzer/Stingray-Generate-Password/actions/workflows/build-releases.yml)

| Branch | Build | Test results |
| --- | --- | --- |
| `main` | [![main build](https://github.com/GregFinzer/Stingray-Generate-Password/actions/workflows/coverage.yml/badge.svg?branch=main&event=push)](https://github.com/GregFinzer/Stingray-Generate-Password/actions/workflows/coverage.yml?query=branch%3Amain+event%3Apush) | [View main results](https://github.com/GregFinzer/Stingray-Generate-Password/actions/workflows/coverage.yml?query=branch%3Amain+event%3Apush) |

Open feature PRs against `main`. The revision workflow increments the Cargo revision on same-repository branches. CI runs Rust unit tests and pipeline integration tests, then publishes a summary and a downloadable `test-results` artifact. UI tests are optional local checks.

The main build badge tracks CI validation. Once it passes, GitHub Pages publishes the documentation and measured Rust line coverage while a separate workflow builds the packages. Use a merge commit to publish a release tagged with the application version.

[Pipeline setup and merge requirements](docs/Developer/Build-Test-And-Package.md#pipeline-setup)

## Screenshot

![Stingray Generate Password in dark mode with Readable Nonsense selected](docs/images/Dark-Mode.png)

## Top Features

- [Choose Readable Nonsense, Popular Words, All Words or Unreadable](docs/User/Main-Page.md#word-style)
- [Set minimum and maximum lengths and character counts](docs/User/Main-Page.md#minimum-length)
- [Choose where digits and symbols appear](docs/User/Main-Page.md#number-position)
- [Limit special characters to those a site accepts](docs/User/Main-Page.md#valid-special-characters)
- [Generate up to 10,000 passwords at once](docs/User/Main-Page.md#passwords-to-generate)
- [Copy the entire batch](docs/User/Main-Page.md#copy-all)
- [Check a password against the current rules](docs/User/Main-Page.md#check)
- [Choose Blue, Dark or Silver themes](docs/User/Themes.md)

[**Full Documentation**](https://gregfinzer.github.io/Stingray-Generate-Password/)

## System Requirements

The project does not publish tested minimum OS, disk or RAM requirements. The following are planning estimates for x86-64 and ARM64. Allow extra space for dependencies, logs and the WebView cache.

- **Windows** — Windows 10 or 11, 50 MB free disk and 512 MB available RAM. Windows 11 includes [WebView2](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/distribution). Most Windows 10 systems have it. Install the [Evergreen Runtime](https://developer.microsoft.com/en-us/microsoft-edge/webview2/) if missing.
- **Mac** — macOS 12 or newer with built-in WebKit, 50 MB free disk and 512 MB available RAM.
- **Linux** — Ubuntu 24.04 or a compatible desktop distribution, 50 MB free disk and 512 MB available RAM. Native packages declare their dependencies. For the AppImage, install GTK 3, WebKitGTK 4.1 and FUSE. On Ubuntu 24.04 run `sudo apt install libgtk-3-0t64 libwebkit2gtk-4.1-0 libfuse2t64`.

## Installation

Choose the package for your OS and processor from [GitHub Releases](https://github.com/GregFinzer/Stingray-Generate-Password/releases). If no release is available, download the corresponding artifact from a successful [Build releases run](https://github.com/GregFinzer/Stingray-Generate-Password/actions/workflows/build-releases.yml) and extract the outer archive, or [build from source](docs/Developer/Getting-Started.md).

- **Windows** — Run the `-Installer.exe` for x86_64 (Intel or AMD) or arm64 (Windows on Arm), then open Stingray Generate Password from the Start menu. To run without installing, extract the matching ZIP and double-click `Stingray Generate Password.exe`.
- **Windows PortableApps (when manually published)** — Run the matching `.paf.exe` installer and select a portable folder or your PortableApps.com Platform directory. Launch using `StingrayGeneratePasswordPortable.exe`. The host still needs WebView2. Settings, logs and WebView data stay in the portable `Data` directory.
- **Mac** — Extract the Mac ZIP, move `Stingray Generate Password.app` into Applications and open it. Choose arm64 for Apple silicon or x86_64 for Intel. The packaging script uses ad hoc signing, so macOS may block the first launch.

### Linux

Run the command for your distribution in the download folder. Replace `x86_64` with `arm64` on ARM64 systems.

| Distribution | Install command |
| --- | --- |
| Debian or Ubuntu | `sudo apt install ./Stingray-Generate-Password-Linux-x86_64.deb` |
| Fedora | `sudo dnf install ./Stingray-Generate-Password-Linux-x86_64.rpm` |
| Arch Linux | `sudo pacman -U ./Stingray-Generate-Password-Linux-x86_64.pkg.tar.zst` |

After installation, open **Stingray Generate Password** from the applications menu or run `stingray-generate-password`.

To run the AppImage without installing a package, use these commands.

```bash
chmod +x Stingray-Generate-Password-Linux-x86_64.AppImage
./Stingray-Generate-Password-Linux-x86_64.AppImage
```

For a manually built Flatpak, configure Flathub for the GNOME runtime, then run `flatpak install --user ./Stingray-Generate-Password-Linux-x86_64.flatpak`. Launch it with `flatpak run io.github.GregFinzer.StingrayGeneratePassword`.

Flatpak and PortableApps.com are optional manual packages; they are not built by the release pipeline. See [Manual Packaging and Store Submission](docs/Developer/Manual-Packaging.md) for instructions.

## AI Notice

This is a vibe coded application in Rust.  These checks must pass before any pull request is merged.

* cargo fmt is used to format the code according to Rust standards.
* All unit tests must pass.
* Rust unit tests must cover at least 90% of lines outside the native UI entry point (`src/main.rs`) and test code.
* cargo clippy is used to ensure code quality.  It must pass before a PR is merged.
* CodeQL is used as a security audit.
* cargo audit is used as a security audit for dependencies.
* Gitleaks is used to ensure no secrets are checked in.

Dependabot is configured to run daily on the repository and weekly on GitHub actions dependencies.

## View Log Files

Choose **Help → View Log Files** and open `password-YYYYMMDD.log` in a text editor. The app keeps the five newest daily files. Logs can include generation settings. Review them before sharing.

- **Windows** — `%LOCALAPPDATA%\StingrayGeneratePassword\Logs`
- **Mac** — `~/Library/Application Support/StingrayGeneratePassword/Logs`
- **Linux** — `$XDG_DATA_HOME/StingrayGeneratePassword/Logs`, normally `~/.local/share/StingrayGeneratePassword/Logs`
- **Flatpak** — `~/.var/app/io.github.GregFinzer.StingrayGeneratePassword/data/StingrayGeneratePassword/Logs`
- **PortableApps** — `Data/Logs` under the portable app folder.

## Settings Files

On exit, the app saves the theme and valid generation settings in `settings.json`. Generated passwords and the password you check are excluded. **Reset settings** restores generation defaults and preserves the theme.

- **Windows** — `%APPDATA%\StingrayGeneratePassword\settings.json`
- **Mac** — `~/Library/Application Support/StingrayGeneratePassword/settings.json`
- **Linux** — `$XDG_CONFIG_HOME/StingrayGeneratePassword/settings.json`, normally `~/.config/StingrayGeneratePassword/settings.json`
- **Flatpak** — `~/.var/app/io.github.GregFinzer.StingrayGeneratePassword/config/StingrayGeneratePassword/settings.json`
- **PortableApps** — `Data/settings.json` under the portable app folder.

The default file uses inclusive minimum and maximum pairs. The legacy `dark` flag is retained for older releases. For compatibility, lowercase limits use separate keys.

```json
{
  "theme": "Blue",
  "dark": false,
  "options": {
    "style": "ReadableNonsense",
    "length": [15, 20],
    "numbers": [2, 2],
    "specials": [1, 1],
    "uppercase": [1, 1024],
    "lowercase": 1,
    "lowercase_max": 1024,
    "words": [2, 3],
    "symbols": "@!$%+/=~",
    "number_position": "Random",
    "special_position": "Random",
    "count": 100
  }
}
```

## Development

- [Architecture](docs/Developer/Architecture.md)
- [Environment Setup](docs/Developer/Environment-Setup.md)
- [Getting Started](docs/Developer/Getting-Started.md)
- [Build, Test and Package](docs/Developer/Build-Test-And-Package.md)
- [Manual Packaging and Store Submission](docs/Developer/Manual-Packaging.md)
- [GitHub Actions Workflows](docs/Developer/GitHub-Actions-Workflows.md)
- [License](LICENSE)
- [**Full Documentation**](https://gregfinzer.github.io/Stingray-Generate-Password/)
