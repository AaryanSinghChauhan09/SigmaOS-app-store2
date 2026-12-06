//! SigmaOS App Store App Store Compatibility Layer
//!
//! App Store app store compatibility for SigmaOS
//! Provides app store and application distribution

#![forbid(unsafe_code)]

pub mod app;
pub mod category;
pub mod config;
pub mod install;
pub mod review;
pub mod search;

pub use app::*;
pub use category::*;
pub use config::*;
pub use install::*;
pub use review::*;
pub use search::*;

/// App store compatibility layer
pub struct AppStore {
    pub config: AppStoreConfig,
    pub app: AppManager,
    pub category: CategoryManager,
    pub search: SearchManager,
}

impl AppStore {
    /// Create new app store instance
    pub fn new() -> anyhow::Result<Self> {
        let config = AppStoreConfig::load_default()?;
        let app = AppManager::new(config.clone())?;
        let category = CategoryManager::new(config.clone())?;
        let search = SearchManager::new(config.clone())?;
        Ok(Self {
            config,
            app,
            category,
            search,
        })
    }

    /// Initialize app store
    pub async fn init(&mut self) -> anyhow::Result<()> {
        self.app.init().await?;
        self.category.init().await?;
        self.search.init().await?;
        Ok(())
    }

    /// Shutdown app store
    pub async fn shutdown(&mut self) -> anyhow::Result<()> {
        self.app.shutdown().await?;
        self.category.shutdown().await?;
        self.search.shutdown().await?;
        Ok(())
    }
}
