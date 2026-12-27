# Stingray Generate Password

## Description

Generate passwords offline on Windows, macOS and Linux. Choose words or individual letters, specify where digits and symbols go, and check a password against the same rules. The app includes both [word lists](WORDLISTS.md).

To start, set **Passwords to generate** to **1** and click **Generate Passwords**. Use **Copy all** to copy the result. **Clear** empties the app's password fields but leaves your clipboard unchanged.

## Screenshot

![Dark mode with password settings, twelve example passwords and the check field](Documentation/Images/DarkMode.png)

These examples are public. Generate a fresh password for your own use.

## Top Features

- [Choose from four word styles](Documentation/User/style.md)
- [Set an exact length or a range](Documentation/User/length.md)
- [Choose how many words to include](Documentation/User/words.md)
- [Position digits](Documentation/User/number_position.md)
- [Limit symbols to those a site accepts](Documentation/User/symbols.md)
- [Position special characters independently](Documentation/User/special_position.md)
- [Generate up to 10,000 passwords at once](Documentation/User/count.md)
- [Copy the entire batch](Documentation/User/copy.md)
- [Check a password against your rules](Documentation/User/check.md)
- [Switch between dark and light mode](Documentation/User/dark.md)

**[Full User Documentation](Documentation/User/Index.md)**

## System Requirements

The project has no verified minimum OS, disk or memory specifications. The following are planning estimates for x86_64 and arm64 desktops. Disk allowances cover the application only. Allow additional space for dependencies, logs and debug symbols.

- **Windows** — Plan for Windows 11, 100 MB free and 4 GB system RAM. Install the [Microsoft Edge WebView2 Evergreen Runtime](https://developer.microsoft.com/en-us/microsoft-edge/webview2/) if missing.
- **macOS** — Plan for macOS 14 or later, 100 MB free and 4 GB system RAM. WebKit comes with macOS.
- **Linux** — Use Ubuntu 24.04 as the build reference, with 100 MB free and 4 GB system RAM. Install GTK 3, [WebKitGTK 4.1](https://packages.ubuntu.com/en/noble/libs/libwebkit2gtk-4.1-0) and a desktop portal with a backend for your desktop. The AppImage uses host libraries.

## Installation

Download the package for your system from [Releases](https://github.com/GregFinzer/Stingray-Generate-Password/releases) when available. Alternatively, sign in to GitHub, open a successful [Build releases run](https://github.com/GregFinzer/Stingray-Generate-Password/actions/workflows/build-releases.yml), download the matching artifact and extract the outer ZIP. If no build is available, [build from source](Documentation/GettingStarted.md).

Choose **x86_64** for Intel or AMD PCs and Intel Macs, or **arm64** for ARM PCs and Apple silicon.

### Windows

Extract the Windows ZIP into a folder you can write to. Keep the files together and double-click **Stingray Generate Password.exe**.

### macOS

Extract the Mac application ZIP and drag **Stingray Generate Password.app** to **Applications**. Open it from Finder. The packaging script uses ad hoc signing without notarization. If macOS blocks the app, use a trusted build or build locally. The separate dSYM archive is for debugging.

### Linux

On Ubuntu 24.04, install the runtime packages and launch the downloaded file from its directory. Replace `x86_64` with `arm64` for ARM.

```sh
sudo apt update
sudo apt install libgtk-3-0t64 libwebkit2gtk-4.1-0 xdg-desktop-portal xdg-desktop-portal-gtk
chmod +x Stingray-Generate-Password-Linux-x86_64.AppImage
./Stingray-Generate-Password-Linux-x86_64.AppImage
```

If FUSE mounting is unavailable, add `--appimage-extract-and-run` to the launch command.

## AI Notice

This is a vibe coded application in Rust.  These checks must pass before any pull request is merged.
* cargo fmt is used to format the code according to Rust standards.
* All unit tests must pass.
* Minimum test coverage is 90%.
* cargo clippy is used to ensure code quality.  It must pass before a PR is merged.
* CodeQL is used as a security audit.
* cargo audit is used as a security audit for dependencies.
* Gitleaks is used to ensure no secrets are checked in.

Dependabot is configured to run daily on the repository and weekly on GitHub actions dependencies.

> The notice states the intended merge policy. The [checked-in coverage workflow](.github/workflows/coverage.yml) runs the form tests and enforces 90% Rust line coverage on Linux. This checkout does not establish enforcement of the other checks or confirm the Dependabot schedule.

## View Log Files

Choose **Help → View Log Files** and open `password-YYYYMMDD.log` in a text editor. The app keeps up to five daily files dated in UTC.

- **Windows** — `%LOCALAPPDATA%\StingrayGeneratePassword\Logs`
- **macOS** — `~/Library/Application Support/StingrayGeneratePassword/Logs`
- **Linux** — `~/.local/share/StingrayGeneratePassword/Logs` or `$XDG_DATA_HOME/StingrayGeneratePassword/Logs`

Generation events include validated settings, including symbols and theme. The app excludes password values and clipboard contents from these logs. [Review error reports](Documentation/User/toggle.md) before sharing them. They can include unsaved settings, system details and your comments.

## Settings Files

When you close the app, it saves the theme and valid generation options in `settings.json`. If the current rules cannot generate a password, the app retains the previous accepted options. The file excludes generated passwords and the password you checked.

- **Windows** — `%APPDATA%\StingrayGeneratePassword\settings.json`
- **macOS** — `~/Library/Application Support/StingrayGeneratePassword/settings.json`
- **Linux** — `~/.config/StingrayGeneratePassword/settings.json` or `$XDG_CONFIG_HOME/StingrayGeneratePassword/settings.json`

The defaults below use inclusive minimum and maximum pairs. Lowercase limits use separate fields for compatibility with older versions.

```json
{
  "dark": false,
  "options": {
    "count": 100,
    "length": [15, 20],
    "lowercase": 1,
    "lowercase_max": 1024,
    "number_position": "Random",
    "numbers": [2, 2],
    "special_position": "Random",
    "specials": [1, 1],
    "style": "ReadableNonsense",
    "symbols": "@!$%+/=~",
    "uppercase": [1, 1024],
    "words": [2, 3]
  }
}
```

[Reset settings](Documentation/User/reset.md) restores the generation defaults and keeps the current theme.

## Development

[Getting started](Documentation/GettingStarted.md) · [Environment setup](Documentation/Developer/EnvironmentSetup.md) · [Build, test and package](Documentation/Developer/GettingStarted.md) · [Architecture](Documentation/Developer/Architecture.md) · [MIT license](LICENSE)
