use crate::{dictionary::Dictionary, generator::Generator, options::Options};
use serde::{Deserialize, Serialize};
use std::{
    fs, io,
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;

const DIRECTORY: &str = "StingrayGeneratePassword";

pub(crate) fn webview_dir() -> Option<PathBuf> {
    Some(dirs::cache_dir()?.join(DIRECTORY).join("WebView"))
}

pub(crate) fn log_dir() -> Option<PathBuf> {
    Some(dirs::data_local_dir()?.join(DIRECTORY).join("Logs"))
}

pub(crate) fn settings_path() -> Option<PathBuf> {
    Some(dirs::config_dir()?.join(DIRECTORY).join("settings.json"))
}

#[derive(Debug, Default, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub(crate) struct Preferences {
    pub options: Options,
    pub dark: bool,
}

impl Preferences {
    /// # Errors
    /// Reports unreadable, malformed or infeasible saved settings.
    pub fn load(path: &Path, dictionary: &Dictionary) -> io::Result<Self> {
        let file = match fs::File::open(path) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            result => result?,
        };
        let preferences: Self = serde_json::from_reader(file)?;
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
        serde_json::to_writer_pretty(&mut file, self)?;
        file.as_file().sync_all()?;
        file.persist(path)?;
        Ok(())
    }
}
