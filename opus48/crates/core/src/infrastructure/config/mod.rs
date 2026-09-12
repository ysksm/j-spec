//! File-backed `ConfigStore` (`settings.json`) under the resolved data root (docs/23).

use std::path::PathBuf;

use crate::domain::models::ConfigSettings;
use crate::domain::repository::ConfigStore;
use crate::error::Result;
use crate::infrastructure::paths;

/// Reads/writes `settings.json`. The data root is resolved once at construction.
pub struct FileConfigStore {
    root: PathBuf,
}

impl FileConfigStore {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    pub fn settings_path(&self) -> PathBuf {
        paths::settings_path(&self.root)
    }
}

impl ConfigStore for FileConfigStore {
    fn load(&self) -> Result<ConfigSettings> {
        let path = self.settings_path();
        if !path.exists() {
            return Ok(ConfigSettings::default());
        }
        let text = std::fs::read_to_string(&path)?;
        let settings = serde_json::from_str(&text)?;
        Ok(settings)
    }

    fn save(&self, settings: &ConfigSettings) -> Result<()> {
        paths::ensure_data_root(&self.root)?;
        let text = serde_json::to_string_pretty(settings)?;
        // Atomic-ish write: write to a temp file then rename (rename is atomic on Windows/NTFS too).
        let path = self.settings_path();
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, text)?;
        std::fs::rename(&tmp, &path)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_then_load_roundtrip() {
        let dir = std::env::temp_dir().join(format!("gjrs-cfg-{}", std::process::id()));
        let store = FileConfigStore::new(dir.clone());
        let mut s = ConfigSettings::default();
        s.jira.endpoint = "https://x.atlassian.net".into();
        s.jira.email = "a@b.c".into();
        s.jira.api_token = "secret".into();
        store.save(&s).unwrap();
        let loaded = store.load().unwrap();
        assert_eq!(loaded.jira.endpoint, "https://x.atlassian.net");
        assert_eq!(loaded.jira.api_token, "secret");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_file_is_default() {
        let dir = std::env::temp_dir().join("gjrs-cfg-missing-xyz");
        let _ = std::fs::remove_dir_all(&dir);
        let store = FileConfigStore::new(dir);
        let s = store.load().unwrap();
        assert!(s.jira.endpoint.is_empty());
    }
}
