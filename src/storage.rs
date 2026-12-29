use crate::{dictionary::Dictionary, generator::Generator, options::Options};
use serde::{Deserialize, Serialize};
use std::{
    fs, io,
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;

const DIRECTORY: &str = "StingrayGeneratePassword";

fn data_root(fallback: fn() -> Option<PathBuf>) -> Option<PathBuf> {
    #[cfg(windows)]
    if let Some(path) = std::env::var_os("STINGRAY_PORTABLE_DATA").filter(|p| !p.is_empty()) {
        return Some(PathBuf::from(path));
    }
    Some(fallback()?.join(DIRECTORY))
}

pub(crate) fn webview_dir() -> Option<PathBuf> {
    Some(data_root(dirs::cache_dir)?.join("WebView"))
}

pub(crate) fn log_dir() -> Option<PathBuf> {
    Some(data_root(dirs::data_local_dir)?.join("Logs"))
}

pub(crate) fn settings_path() -> Option<PathBuf> {
    Some(data_root(dirs::config_dir)?.join("settings.json"))
}

#[derive(Debug, Default, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub(crate) enum Theme {
    #[default]
    Blue,
    Dark,
    Silver,
}

impl Theme {
    pub fn name(self) -> &'static str {
        match self {
            Self::Blue => "Blue",
            Self::Dark => "Dark",
            Self::Silver => "Silver",
        }
    }
}

#[derive(Debug, Default, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub(crate) struct Preferences {
    pub options: Options,
    pub theme: Theme,
}

impl Preferences {
    /// # Errors
    /// Reports unreadable, malformed or infeasible saved settings.
    pub fn load(path: &Path, dictionary: &Dictionary) -> io::Result<Self> {
        let file = match fs::File::open(path) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            result => result?,
        };
        let mut saved: serde_json::Value = serde_json::from_reader(file)?;
        if let Some(options) = saved.get_mut("options").and_then(|v| v.as_object_mut())
            && let Some(maximum) = options.remove("lowercase_max")
            && let Some(minimum) = options.get_mut("lowercase")
        {
            *minimum = serde_json::json!([minimum, maximum]);
        }
        // Migrate settings written before the three-theme selector.
        if saved.is_object() && saved.get("theme").is_none() {
            saved["theme"] = serde_json::json!(if saved.get("dark").and_then(|v| v.as_bool())
                == Some(true)
            {
                Theme::Dark
            } else {
                Theme::Blue
            });
        }
        let preferences: Self = serde_json::from_value(saved)?;
        Generator::new(&preferences.options, dictionary)
            .map_err(|message| io::Error::new(io::ErrorKind::InvalidData, message))?;
        Ok(preferences)
    }

    /// # Errors
    /// Returns the I/O error if atomic replacement fails.
    pub fn save(&self, path: &Path) -> io::Result<()> {
        let parent = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
        fs::create_dir_all(parent)?;
        let mut file = NamedTempFile::new_in(parent)?;
        // Older releases require a scalar minimum and ignore the extra maximum.
        // Keep the range representation for the WebView and diagnostics.
        let mut saved = serde_json::to_value(self)?;
        // Older versions also expect the boolean theme preference.
        saved["dark"] = (self.theme == Theme::Dark).into();
        saved["options"]["lowercase"] = self.options.lowercase.0.into();
        saved["options"]["lowercase_max"] = self.options.lowercase.1.into();
        serde_json::to_writer_pretty(&mut file, &saved)?;
        file.as_file().sync_all()?;
        file.persist(path)?;
        Ok(())
    }
}
