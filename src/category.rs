//! Category taxonomy for the app catalog.

use crate::config::AppStoreConfig;
use anyhow::Result;

/// A catalog category.
#[derive(Debug, Clone)]
pub struct Category {
    pub id: String,
    pub name: String,
    pub description: String,
}

/// Built-in category taxonomy.
pub const DEFAULT_CATEGORIES: &[(&str, &str, &str)] = &[
    ("browser", "Web Browsers", "Web browsers and related tools"),
    ("editor", "Text Editors", "Text and code editors"),
    ("media", "Media Players", "Audio and video playback"),
    ("office", "Office", "Documents, spreadsheets, presentations"),
    (
        "system",
        "System Tools",
        "System configuration and utilities",
    ),
    ("development", "Development", "IDEs, SDKs, and dev tools"),
    ("network", "Network", "Remote access and networking tools"),
    ("graphics", "Graphics", "Image, vector, and 3D tools"),
];

/// Manages the category taxonomy.
pub struct CategoryManager {
    categories: Vec<Category>,
}

impl CategoryManager {
    pub fn new(_config: AppStoreConfig) -> Result<Self> {
        let categories = DEFAULT_CATEGORIES
            .iter()
            .map(|(id, name, description)| Category {
                id: (*id).to_string(),
                name: (*name).to_string(),
                description: (*description).to_string(),
            })
            .collect();
        Ok(Self { categories })
    }

    pub async fn init(&mut self) -> Result<()> {
        log::info!(
            "category manager initialised ({} categories)",
            self.categories.len()
        );
        Ok(())
    }

    pub async fn shutdown(&mut self) -> Result<()> {
        Ok(())
    }

    /// Find a category by id.
    pub fn get(&self, id: &str) -> Option<&Category> {
        self.categories.iter().find(|c| c.id == id)
    }

    /// All categories.
    pub fn all(&self) -> &[Category] {
        &self.categories
    }

    /// Register a custom category; fails on duplicate id.
    pub fn add(&mut self, category: Category) -> Result<()> {
        if self.categories.iter().any(|c| c.id == category.id) {
            anyhow::bail!("category already exists: {}", category.id);
        }
        self.categories.push(category);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mgr() -> CategoryManager {
        let c = AppStoreConfig::default();
        CategoryManager::new(c).unwrap()
    }

    #[test]
    fn test_default_taxonomy_aaa() {
        // Arrange
        let m = mgr();
        // Act & Assert
        assert!(m.get("browser").is_some());
        assert!(m.get("development").is_some());
        assert!(m.get("nonexistent").is_none());
    }

    #[tokio::test]
    async fn test_add_custom_category_aaa() {
        // Arrange
        let mut m = mgr();
        // Act
        m.add(Category {
            id: "gaming".into(),
            name: "Games".into(),
            description: "Games and emulators".into(),
        })
        .unwrap();
        // Assert
        assert!(m.get("gaming").is_some());
        assert!(m
            .add(Category {
                id: "gaming".into(),
                name: "x".into(),
                description: String::new()
            })
            .is_err());
    }
}
