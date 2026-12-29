//! Linux application identity for compositor-provided window decorations.
use std::{
    env, fs, io,
    io::Write,
    path::{Path, PathBuf},
};

pub(crate) const NATIVE_ID: &str = "io.github.GregFinzer.StingrayGeneratePassword.Native";
const INSTALLED_ID: &str = "io.github.GregFinzer.StingrayGeneratePassword.Installed";
pub(crate) const FLATPAK_ID: &str = "io.github.GregFinzer.StingrayGeneratePassword";
const GENERATED: &str = "X-Stingray-Generated=true";
const ICON: &[u8] = include_bytes!("../assets/Icon.png");

pub(crate) fn application_id() -> &'static str {
    if env::var_os("FLATPAK_ID").is_some() || Path::new("/.flatpak-info").exists() {
        FLATPAK_ID
    } else if env::current_exe()
        .is_ok_and(|exe| exe == Path::new("/usr/bin/stingray-generate-password"))
    {
        INSTALLED_ID
    } else {
        NATIVE_ID
    }
}

/// Registers only a per-user, hidden fallback for uninstalled Linux builds.
/// Flatpak and existing desktop integrations supply their own identity.
pub(crate) fn prepare() -> io::Result<()> {
    if application_id() != NATIVE_ID {
        return Ok(());
    }
    let data = dirs::data_dir().ok_or(io::ErrorKind::NotFound)?;
    let desktop_name = format!("{NATIVE_ID}.desktop");
    let path = data.join("applications").join(&desktop_name);
    if !path.exists() && gtk::gio::DesktopAppInfo::new(&desktop_name).is_some() {
        return Ok(());
    }
    let executable = match env::var_os("APPIMAGE") {
        Some(path) if Path::new(&path).is_absolute() => PathBuf::from(path),
        _ => env::current_exe()?,
    };
    register(&data, &executable)
}

fn register(data: &Path, executable: &Path) -> io::Result<()> {
    let desktop = data
        .join("applications")
        .join(format!("{NATIVE_ID}.desktop"));
    // Do not overwrite a launcher created by the user or a package manager.
    match fs::read_to_string(&desktop) {
        Ok(entry) if !entry.lines().any(|line| line == GENERATED) => return Ok(()),
        Ok(_) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    let icon = data.join("StingrayGeneratePassword").join("Icon.png");
    let entry = desktop_entry(executable, &icon)?;
    write_if_changed(&icon, ICON)?;
    write_if_changed(&desktop, entry.as_bytes())
}

fn desktop_entry(executable: &Path, icon: &Path) -> io::Result<String> {
    let executable = executable.to_str().ok_or(io::ErrorKind::InvalidData)?;
    let icon = icon.to_str().ok_or(io::ErrorKind::InvalidData)?;
    if executable.contains(['\n', '\r']) || icon.contains(['\n', '\r']) {
        return Err(io::ErrorKind::InvalidData.into());
    }
    // The desktop entry Exec field has its own quoting and field-code rules.
    let quoted = executable
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('$', "\\$")
        .replace('`', "\\`")
        .replace('%', "%%");
    let entry = gtk::glib::KeyFile::new();
    let group = "Desktop Entry";
    entry.set_string(group, "Type", "Application");
    entry.set_string(group, "Name", crate::NAME);
    entry.set_string(group, "Exec", &format!("\"{quoted}\""));
    entry.set_string(group, "Icon", icon);
    entry.set_string(group, "StartupWMClass", NATIVE_ID);
    entry.set_boolean(group, "Terminal", false);
    entry.set_boolean(group, "NoDisplay", true);
    entry.set_boolean(group, "X-Stingray-Generated", true);
    Ok(entry.to_data().to_string())
}

fn write_if_changed(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if fs::read(path).is_ok_and(|existing| existing == bytes) {
        return Ok(());
    }
    let parent = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
    fs::create_dir_all(parent)?;
    let mut file = tempfile::NamedTempFile::new_in(parent)?;
    file.write_all(bytes)?;
    file.persist(path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    #![allow(non_snake_case)]
    use super::*;

    #[test]
    fn Should_Keep_The_Utilities_Launcher_Separate_From_The_Hidden_Fallback() {
        let manifest = include_str!("../packaging/nfpm.yaml");
        let launcher = include_str!("../packaging/stingray-generate-password.desktop");
        assert_ne!(INSTALLED_ID, NATIVE_ID);
        assert!(manifest.contains(&format!("/usr/share/applications/{INSTALLED_ID}.desktop")));
        assert!(manifest.contains(&format!("/apps/{INSTALLED_ID}.png")));
        assert!(launcher.contains(&format!("Icon={INSTALLED_ID}")));
        assert!(launcher.contains(&format!("StartupWMClass={INSTALLED_ID}")));
        assert!(launcher.lines().any(|line| line == "Categories=Utility;"));
        assert!(!launcher.contains("NoDisplay=true"));
    }

    #[test]
    fn Should_Register_The_Matching_Hidden_Entry_And_Icon() -> io::Result<()> {
        let data = tempfile::tempdir()?;
        let executable = Path::new("/usr/bin/true");
        register(data.path(), executable)?;
        let desktop = data
            .path()
            .join("applications")
            .join(format!("{NATIVE_ID}.desktop"));
        let icon = data.path().join("StingrayGeneratePassword/Icon.png");
        let entry = fs::read_to_string(&desktop)?;
        assert!(entry.contains(GENERATED));
        assert!(entry.contains("NoDisplay=true"));
        assert!(entry.contains(&format!("StartupWMClass={NATIVE_ID}")));
        assert!(entry.contains(&format!("Icon={}", icon.display())));
        assert_eq!(fs::read(&icon)?, ICON);
        let launcher = gtk::gio::DesktopAppInfo::from_filename(&desktop)
            .expect("Generated entry is recognized by GIO");
        assert!(launcher.is_nodisplay());

        register(data.path(), Path::new("/usr/bin/false"))?;
        assert!(fs::read_to_string(&desktop)?.contains("Exec=\"/usr/bin/false\""));
        let custom = "[Desktop Entry]\nName=Custom Launcher\n";
        fs::write(&desktop, custom)?;
        register(data.path(), executable)?;
        assert_eq!(fs::read_to_string(&desktop)?, custom);
        Ok(())
    }

    #[test]
    fn Should_Quote_Executable_And_Reject_Newlines() {
        let entry = desktop_entry(
            Path::new("/tmp/App 100%.AppImage"),
            Path::new("/tmp/icon.png"),
        )
        .unwrap();
        assert!(entry.contains("Exec=\"/tmp/App 100%%.AppImage\""));
        assert!(desktop_entry(Path::new("/tmp/bad\npath"), Path::new("/tmp/icon.png")).is_err());
    }
}
