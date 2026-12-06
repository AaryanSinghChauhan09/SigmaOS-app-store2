//! Install/uninstall operations for catalog apps.

use crate::app::AppManager;
use crate::config::AppStoreConfig;
use anyhow::Result;
use std::path::PathBuf;

/// Tracks installation state transitions and records an install log.
pub struct InstallManager {
    log_path: PathBuf,
}

impl InstallManager {
    pub fn new(config: AppStoreConfig) -> Result<Self> {
        Ok(Self {
            log_path: PathBuf::from(&config.data_dir).join("install.log"),
        })
    }

    pub async fn init(&mut self) -> Result<()> {
        Ok(())
    }

    pub async fn shutdown(&mut self) -> Result<()> {
        Ok(())
    }

    /// Install an app: verify it exists in the catalog, mark installed,
    /// and append an entry to the install log.
    pub fn install(&self, apps: &mut AppManager, id: &str) -> Result<()> {
        if apps.get(id).is_none() {
            anyhow::bail!("cannot install unknown app: {id}");
        }
        apps.set_installed(id, true)?;
        self.log(&format!("install {id}"))
    }

    /// Uninstall an app: mark not-installed and log it.
    pub fn uninstall(&self, apps: &mut AppManager, id: &str) -> Result<()> {
        if apps.get(id).is_none() {
            anyhow::bail!("cannot uninstall unknown app: {id}");
        }
        apps.set_installed(id, false)?;
        self.log(&format!("uninstall {id}"))
    }

    fn log(&self, msg: &str) -> Result<()> {
        if let Some(parent) = self.log_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        use std::io::Write;
        let mut f = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.log_path)?;
        writeln!(f, "{} {}", chrono_like_timestamp(), msg)?;
        Ok(())
    }
}

fn chrono_like_timestamp() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::{AppEntry, AppManager};

    fn cfg() -> AppStoreConfig {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static N: AtomicUsize = AtomicUsize::new(0);
        let id = N.fetch_add(1, Ordering::SeqCst);
        AppStoreConfig {
            config_dir: "/tmp".into(),
            data_dir: format!("/tmp/sigmaos-install-test-{}-{id}", std::process::id()),
            cache_dir: "/tmp".into(),
            log_dir: "/tmp".into(),
        }
    }

    fn setup() -> (InstallManager, AppManager) {
        let c = cfg();
        let im = InstallManager::new(c.clone()).unwrap();
        let mut am = AppManager::new(c).unwrap();
        am.register(AppEntry {
            id: "firefox".into(),
            name: "Firefox".into(),
            version: "1.0".into(),
            category: "browser".into(),
            description: String::new(),
            installed: false,
        })
        .unwrap();
        (im, am)
    }

    #[test]
    fn test_install_marks_and_logs_aaa() {
        // Arrange
        let (im, mut am) = setup();
        // Act
        im.install(&mut am, "firefox").unwrap();
        // Assert
        assert!(am.get("firefox").unwrap().installed);
        let log = std::fs::read_to_string(im.log_path.clone()).unwrap();
        assert!(log.contains("install firefox"));
    }

    #[test]
    fn test_uninstall_and_unknown_rejected_aaa() {
        // Arrange
        let (im, mut am) = setup();
        // Act & Assert
        assert!(im.install(&mut am, "ghost").is_err());
        im.install(&mut am, "firefox").unwrap();
        im.uninstall(&mut am, "firefox").unwrap();
        assert!(!am.get("firefox").unwrap().installed);
    }
}
