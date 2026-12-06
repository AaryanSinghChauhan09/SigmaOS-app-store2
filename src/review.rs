//! User reviews for catalog apps.

use crate::config::AppStoreConfig;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

/// A single user review.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Review {
    pub app_id: String,
    pub author: String,
    pub rating: u8, // 1-5
    pub text: String,
}

/// Aggregated rating for an app.
#[derive(Debug, Clone, Copy)]
pub struct RatingSummary {
    pub count: u32,
    pub average: f64,
}

/// Stores reviews keyed by app id, persisted as JSON.
pub struct ReviewManager {
    reviews: HashMap<String, Vec<Review>>,
    path: PathBuf,
}

impl ReviewManager {
    pub fn new(config: AppStoreConfig) -> Result<Self> {
        let path = PathBuf::from(&config.data_dir).join("reviews.json");
        let reviews = if path.exists() {
            let content = std::fs::read_to_string(&path)?;
            serde_json::from_str(&content)?
        } else {
            HashMap::new()
        };
        Ok(Self { reviews, path })
    }

    pub async fn init(&mut self) -> Result<()> {
        Ok(())
    }

    pub async fn shutdown(&mut self) -> Result<()> {
        self.save()
    }

    fn save(&self) -> Result<()> {
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&self.path, serde_json::to_string_pretty(&self.reviews)?)?;
        Ok(())
    }

    /// Submit a review. Rating must be 1-5.
    pub fn submit(&mut self, review: Review) -> Result<()> {
        if !(1..=5).contains(&review.rating) {
            anyhow::bail!("rating must be 1-5, got {}", review.rating);
        }
        self.reviews
            .entry(review.app_id.clone())
            .or_default()
            .push(review);
        self.save()
    }

    /// All reviews for an app.
    pub fn for_app(&self, app_id: &str) -> &[Review] {
        self.reviews.get(app_id).map(Vec::as_slice).unwrap_or(&[])
    }

    /// Rating summary for an app (0 count if none).
    pub fn summary(&self, app_id: &str) -> RatingSummary {
        let rs = self.for_app(app_id);
        if rs.is_empty() {
            return RatingSummary {
                count: 0,
                average: 0.0,
            };
        }
        let sum: u32 = rs.iter().map(|r| r.rating as u32).sum();
        RatingSummary {
            count: rs.len() as u32,
            average: sum as f64 / rs.len() as f64,
        }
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
            data_dir: format!("/tmp/sigmaos-review-test-{}-{id}", std::process::id()),
            cache_dir: "/tmp".into(),
            log_dir: "/tmp".into(),
        }
    }

    fn review(app: &str, rating: u8) -> Review {
        Review {
            app_id: app.into(),
            author: "tester".into(),
            rating,
            text: String::new(),
        }
    }

    #[test]
    fn test_submit_and_summary_aaa() {
        // Arrange
        let mut m = ReviewManager::new(cfg()).unwrap();
        // Act
        m.submit(review("firefox", 5)).unwrap();
        m.submit(review("firefox", 3)).unwrap();
        // Assert
        let s = m.summary("firefox");
        assert_eq!(s.count, 2);
        assert!((s.average - 4.0).abs() < 1e-9);
        assert_eq!(m.summary("unknown").count, 0);
    }

    #[test]
    fn test_invalid_rating_rejected_aaa() {
        // Arrange
        let mut m = ReviewManager::new(cfg()).unwrap();
        // Act & Assert
        assert!(m.submit(review("firefox", 0)).is_err());
        assert!(m.submit(review("firefox", 6)).is_err());
    }
}
