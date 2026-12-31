use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tezgah_core::Backup;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Folders to look through.
    pub roots: Vec<PathBuf>,
    /// Projects the user does not want to see.
    pub hidden: Vec<PathBuf>,
    pub language: Language,
    /// The last copy of each project on another disk.
    pub backups: HashMap<PathBuf, Backup>,
    /// Where the last copies went.
    pub backup_folder: Option<PathBuf>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Language {
    #[default]
    System,
    Tr,
    En,
}

impl Settings {
    /// Starts fresh when there is no file. A damaged file is kept beside the new one.
    pub fn load(file: &Path) -> Self {
        let Ok(text) = fs::read(file) else { return Self::default() };
        serde_json::from_slice(&text).unwrap_or_else(|_| {
            let _ = fs::rename(file, file.with_extension("damaged.json"));
            Self::default()
        })
    }

    pub fn save(&self, file: &Path) -> io::Result<()> {
        if let Some(folder) = file.parent() {
            fs::create_dir_all(folder)?;
        }
        // Written beside and moved over, so a crash never leaves half a file.
        let new = file.with_extension("new");
        fs::write(&new, serde_json::to_vec_pretty(self)?)?;
        fs::rename(new, file)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_survive_a_round_trip_and_damage() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("deep/settings.json");
        assert_eq!(Settings::load(&file), Settings::default());
        let s = Settings {
            roots: vec!["/a b/ü".into()],
            hidden: vec![],
            language: Language::Tr,
            backups: HashMap::from([(
                "/a b/ü/x".into(),
                Backup {
                    file: "/usb/x".into(),
                    time: 7,
                    bytes: 1,
                    state: u64::MAX,
                },
            )]),
            backup_folder: Some("/usb".into()),
        };
        s.save(&file).unwrap();
        assert_eq!(Settings::load(&file), s);
        fs::write(&file, "{ half").unwrap();
        assert_eq!(Settings::load(&file), Settings::default());
        assert!(file.with_extension("damaged.json").exists());
        fs::write(&file, r#"{"roots": ["/x"], "later": 1}"#).unwrap();
        assert_eq!(Settings::load(&file).roots, [PathBuf::from("/x")]);
    }
}
