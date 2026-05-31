//! Configuration service (docs/30, docs/50, docs/51).

use std::sync::Arc;

use crate::domain::models::ConfigSettings;
use crate::domain::repository::ConfigStore;
use crate::error::{Error, Result};

pub struct ConfigService {
    store: Arc<dyn ConfigStore>,
}

impl ConfigService {
    pub fn new(store: Arc<dyn ConfigStore>) -> Self {
        Self { store }
    }

    /// Load settings as-is (token present). Internal use.
    pub fn load(&self) -> Result<ConfigSettings> {
        self.store.load()
    }

    /// Load settings with the API token redacted (for `config show` / API responses).
    pub fn get_redacted(&self) -> Result<ConfigSettings> {
        Ok(self.load()?.redacted())
    }

    /// Create/overwrite the core Jira settings (`config init` / `config.initialize`).
    pub fn initialize(
        &self,
        endpoint: &str,
        email: &str,
        api_token: &str,
        data_dir: Option<String>,
    ) -> Result<ConfigSettings> {
        if endpoint.is_empty() || email.is_empty() || api_token.is_empty() {
            return Err(Error::Validation(
                "endpoint, email and apiToken are required".into(),
            ));
        }
        let mut settings = self.store.load().unwrap_or_default();
        settings.jira.endpoint = endpoint.trim_end_matches('/').to_string();
        settings.jira.email = email.to_string();
        settings.jira.api_token = api_token.to_string();
        if data_dir.is_some() {
            settings.data_dir = data_dir;
        }
        self.store.save(&settings)?;
        Ok(settings.redacted())
    }

    /// Apply a partial update (merges into existing). Returns redacted result.
    pub fn update(&self, partial: serde_json::Value) -> Result<ConfigSettings> {
        let mut settings = self.store.load().unwrap_or_default();
        let mut current = serde_json::to_value(&settings)?;
        merge(&mut current, &partial);
        settings = serde_json::from_value(current)?;
        self.store.save(&settings)?;
        Ok(settings.redacted())
    }

    /// Set a single dotted key (`sync.marginMinutes 10`).
    pub fn set(&self, key: &str, value: &str) -> Result<ConfigSettings> {
        let mut settings = self.store.load().unwrap_or_default();
        let mut current = serde_json::to_value(&settings)?;
        let parsed: serde_json::Value = serde_json::from_str(value)
            .unwrap_or_else(|_| serde_json::Value::String(value.to_string()));
        set_dotted(&mut current, key, parsed)?;
        settings = serde_json::from_value(current)?;
        self.store.save(&settings)?;
        Ok(settings.redacted())
    }
}

/// Deep-merge `patch` into `base` (objects merge recursively, scalars/arrays replace).
fn merge(base: &mut serde_json::Value, patch: &serde_json::Value) {
    match (base, patch) {
        (serde_json::Value::Object(b), serde_json::Value::Object(p)) => {
            for (k, v) in p {
                merge(b.entry(k.clone()).or_insert(serde_json::Value::Null), v);
            }
        }
        (b, p) => *b = p.clone(),
    }
}

fn set_dotted(root: &mut serde_json::Value, key: &str, value: serde_json::Value) -> Result<()> {
    let parts: Vec<&str> = key.split('.').collect();
    let mut cursor = root;
    for (i, part) in parts.iter().enumerate() {
        let last = i == parts.len() - 1;
        let obj = cursor
            .as_object_mut()
            .ok_or_else(|| Error::Validation(format!("cannot set '{key}': not an object")))?;
        if last {
            obj.insert(part.to_string(), value.clone());
            return Ok(());
        }
        cursor = obj
            .entry(part.to_string())
            .or_insert(serde_json::Value::Object(Default::default()));
    }
    Ok(())
}
