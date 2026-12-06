//! Application catalog management.

use crate::config::AppStoreConfig;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// A single catalog entry.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AppEntry {
    pub id: String,
    pub name: String,
    pub version: String,
    pub category: String,
    pub description: String,
    pub installed: bool,
}

/// Manages the local app catalog persisted as JSON.
pub struct AppManager {
    #[allow(dead_code)]
    config: AppStoreConfig,
    apps: Vec<AppEntry>,
    catalog_path: PathBuf,
}

impl AppManager {
    pub fn new(config: AppStoreConfig) -> Result<Self> {
        let catalog_path = PathBuf::from(&config.data_dir).join("catalog.json");
        let apps = Self::load_catalog(&catalog_path)?;
        Ok(Self {
            config,
            apps,
            catalog_path,
        })
    }

    fn load_catalog(path: &PathBuf) -> Result<Vec<AppEntry>> {
        if path.exists() {
            let content = std::fs::read_to_string(path)?;
            Ok(serde_json::from_str(&content)?)
        } else {
            Ok(Vec::new())
        }
    }

    fn save_catalog(&self) -> Result<()> {
        if let Some(parent) = self.catalog_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let content = serde_json::to_string_pretty(&self.apps)?;
        std::fs::write(&self.catalog_path, content)?;
        Ok(())
    }

    pub async fn init(&mut self) -> Result<()> {
        log::info!("app manager initialised ({} entries)", self.apps.len());
        Ok(())
    }

    pub async fn shutdown(&mut self) -> Result<()> {
        self.save_catalog()?;
        Ok(())
    }

    /// Register a new app in the catalog.
    pub fn register(&mut self, entry: AppEntry) -> Result<()> {
        if self.apps.iter().any(|a| a.id == entry.id) {
            anyhow::bail!("app id already registered: {}", entry.id);
        }
        self.apps.push(entry);
        self.save_catalog()
    }

    /// Mark an app installed/uninstalled.
    pub fn set_installed(&mut self, id: &str, installed: bool) -> Result<()> {
        let app = self
            .apps
            .iter_mut()
            .find(|a| a.id == id)
            .ok_or_else(|| anyhow::anyhow!("unknown app: {id}"))?;
        app.installed = installed;
        self.save_catalog()
    }

    /// Look up an app by id.
    pub fn get(&self, id: &str) -> Option<&AppEntry> {
        self.apps.iter().find(|a| a.id == id)
    }

    /// All catalog entries.
    pub fn all(&self) -> &[AppEntry] {
        &self.apps
    }

    /// Entries in a category.
    pub fn by_category(&self, category: &str) -> Vec<&AppEntry> {
        self.apps
            .iter()
            .filter(|a| a.category == category)
            .collect()
    }

    /// Installed entries only.
    pub fn installed(&self) -> Vec<&AppEntry> {
        self.apps.iter().filter(|a| a.installed).collect()
    }

    pub fn catalog_path(&self) -> &PathBuf {
        &self.catalog_path
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg() -> AppStoreConfig {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static N: AtomicUsize = AtomicUsize::new(0);
        let id = N.fetch_add(1, Ordering::SeqCst);
        AppStoreConfig {
            config_dir: "/tmp".into(),
            data_dir: format!("/tmp/sigmaos-appstore-test-{}-{id}", std::process::id()),
            cache_dir: "/tmp".into(),
            log_dir: "/tmp".into(),
        }
    }

    fn entry(id: &str, cat: &str) -> AppEntry {
        AppEntry {
            id: id.into(),
            name: id.into(),
            version: "1.0.0".into(),
            category: cat.into(),
            description: String::new(),
            installed: false,
        }
    }

    #[tokio::test]
    async fn test_register_and_lookup_aaa() {
        // Arrange
        let mut m = AppManager::new(cfg()).unwrap();
        // Act
        m.register(entry("firefox", "browser")).unwrap();
        // Assert
        assert!(m.get("firefox").is_some());
        assert_eq!(m.all().len(), 1);
    }

    #[tokio::test]
    async fn test_duplicate_id_rejected_aaa() {
        // Arrange
        let mut m = AppManager::new(cfg()).unwrap();
        m.register(entry("firefox", "browser")).unwrap();
        // Act & Assert
        assert!(m.register(entry("firefox", "browser")).is_err());
    }

    #[tokio::test]
    async fn test_install_flag_and_filters_aaa() {
        // Arrange
        let mut m = AppManager::new(cfg()).unwrap();
        m.register(entry("firefox", "browser")).unwrap();
        m.register(entry("vim", "editor")).unwrap();
        // Act
        m.set_installed("firefox", true).unwrap();
        // Assert
        assert_eq!(m.installed().len(), 1);
        assert_eq!(m.by_category("editor").len(), 1);
        assert!(m.set_installed("nope", true).is_err());
    }

    #[tokio::test]
    async fn test_persistence_roundtrip_aaa() {
        // Arrange
        let c = cfg();
        let mut m = AppManager::new(c.clone()).unwrap();
        m.register(entry("firefox", "browser")).unwrap();
        m.shutdown().await.unwrap();
        // Act
        let m2 = AppManager::new(c).unwrap();
        // Assert
        assert_eq!(m2.all().len(), 1);
        assert_eq!(m2.get("firefox").unwrap().name, "firefox");
    }
}
