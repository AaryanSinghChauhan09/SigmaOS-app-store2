//! Catalog search with simple relevance ranking.

use crate::app::AppEntry;
use crate::config::AppStoreConfig;
use anyhow::Result;

/// One search hit with a relevance score.
#[derive(Debug, Clone)]
pub struct SearchHit<'a> {
    pub app: &'a AppEntry,
    pub score: u32,
}

/// Ranks catalog entries against a query.
///
/// Scoring: exact id/name match = 100, name substring = 50,
/// description/category substring = 10 each. Case-insensitive.
pub struct SearchManager {
    #[allow(dead_code)]
    config: AppStoreConfig,
}

impl SearchManager {
    pub fn new(config: AppStoreConfig) -> Result<Self> {
        Ok(Self { config })
    }

    pub async fn init(&mut self) -> Result<()> {
        Ok(())
    }

    pub async fn shutdown(&mut self) -> Result<()> {
        Ok(())
    }

    /// Search `apps` for `query`, returning hits sorted by score desc.
    pub fn search<'a>(&self, apps: &'a [AppEntry], query: &str) -> Vec<SearchHit<'a>> {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return apps
                .iter()
                .map(|a| SearchHit { app: a, score: 0 })
                .collect();
        }
        let mut hits: Vec<SearchHit> = apps
            .iter()
            .filter_map(|a| {
                let score = score_app(a, &q);
                (score > 0).then_some(SearchHit { app: a, score })
            })
            .collect();
        hits.sort_by_key(|h| std::cmp::Reverse(h.score));
        hits
    }
}

fn score_app(a: &AppEntry, q: &str) -> u32 {
    let id = a.id.to_lowercase();
    let name = a.name.to_lowercase();
    let desc = a.description.to_lowercase();
    let cat = a.category.to_lowercase();
    let mut score = 0;
    if id == q || name == q {
        score += 100;
    }
    if name.contains(q) {
        score += 50;
    }
    if desc.contains(q) {
        score += 10;
    }
    if cat.contains(q) {
        score += 10;
    }
    score
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::AppEntry;

    fn app(id: &str, name: &str, desc: &str, cat: &str) -> AppEntry {
        AppEntry {
            id: id.into(),
            name: name.into(),
            version: "1.0.0".into(),
            category: cat.into(),
            description: desc.into(),
            installed: false,
        }
    }

    #[test]
    fn test_exact_match_ranks_first_aaa() {
        // Arrange
        let s = SearchManager::new(AppStoreConfig::default()).unwrap();
        let apps = vec![
            app("firefox-esr", "Firefox ESR", "browser", "browser"),
            app("firefox", "Firefox", "browser", "browser"),
        ];
        // Act
        let hits = s.search(&apps, "firefox");
        // Assert
        assert_eq!(hits[0].app.id, "firefox");
        assert!(hits[0].score >= hits[1].score);
    }

    #[test]
    fn test_description_and_category_match_aaa() {
        // Arrange
        let s = SearchManager::new(AppStoreConfig::default()).unwrap();
        let apps = vec![
            app("gimp", "GIMP", "image editor", "graphics"),
            app("vim", "Vim", "text editor", "editor"),
        ];
        // Act
        let hits = s.search(&apps, "editor");
        // Assert: both match via description/category
        assert_eq!(hits.len(), 2);
    }

    #[test]
    fn test_empty_query_returns_all_aaa() {
        // Arrange
        let s = SearchManager::new(AppStoreConfig::default()).unwrap();
        let apps = vec![app("a", "A", "", "x")];
        // Act & Assert
        assert_eq!(s.search(&apps, "  ").len(), 1);
        assert!(s.search(&apps, "zzz-no-match").is_empty());
    }
}
