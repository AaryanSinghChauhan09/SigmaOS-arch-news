// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS arch-news - Arch news feed and announcement management.
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NewsError {
    EmptyTitle,
    EmptyUrl,
}

impl fmt::Display for NewsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyTitle => write!(f, "title must not be empty"),
            Self::EmptyUrl => write!(f, "URL must not be empty"),
        }
    }
}

impl std::error::Error for NewsError {}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewsItem {
    pub id: String,
    pub title: String,
    pub content: String,
    pub url: String,
    pub published_at: String,
    pub author: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewsFeed {
    pub items: BTreeMap<String, NewsItem>,
    pub last_updated: String,
}

impl NewsFeed {
    pub fn new() -> Self {
        Self {
            items: BTreeMap::new(),
            last_updated: chrono::Utc::now().to_rfc3339(),
        }
    }

    pub fn add_item(&mut self, item: NewsItem) -> Result<(), NewsError> {
        if item.title.is_empty() {
            return Err(NewsError::EmptyTitle);
        }
        if item.url.is_empty() {
            return Err(NewsError::EmptyUrl);
        }
        self.items.insert(item.id.clone(), item);
        self.last_updated = chrono::Utc::now().to_rfc3339();
        Ok(())
    }

    pub fn remove_item(&mut self, id: &str) -> Option<NewsItem> {
        self.items.remove(id)
    }

    pub fn get_item(&self, id: &str) -> Option<&NewsItem> {
        self.items.get(id)
    }

    pub fn list_recent(&self, limit: usize) -> Vec<&NewsItem> {
        self.items.values().rev().take(limit).collect()
    }

    pub fn state_path() -> PathBuf {
        if let Ok(p) = std::env::var("SIGMAOS_ARCH_NEWS_FILE") {
            return PathBuf::from(p);
        }
        let base = std::env::var("XDG_STATE_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|_| {
                let mut p = std::env::var("HOME")
                    .map(PathBuf::from)
                    .unwrap_or_else(|_| PathBuf::from("/tmp"));
                p.push(".local/state");
                p
            });
        base.join("sigmaos/arch-news.json")
    }

    pub fn save_to(&self, path: &PathBuf) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        // Atomic write via sibling temp file + rename; owner-only mode —
        // news state must not be world-writable state.
        let mut tmp = path.clone().into_os_string();
        tmp.push(".tmp");
        let tmp = PathBuf::from(tmp);
        std::fs::write(&tmp, json).map_err(|e| e.to_string())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600))
                .map_err(|e| e.to_string())?;
        }
        std::fs::rename(&tmp, path).map_err(|e| e.to_string())
    }

    pub fn load_from(path: &PathBuf) -> Result<Self, String> {
        if !path.exists() {
            return Ok(Self::new());
        }
        let json = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        serde_json::from_str(&json).map_err(|e| e.to_string())
    }
}

impl Default for NewsFeed {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_feed() {
        let feed = NewsFeed::new();
        assert_eq!(feed.items.len(), 0);
    }

    #[test]
    fn test_add_item() {
        let mut feed = NewsFeed::new();
        let item = NewsItem {
            id: "NEWS-1".to_string(),
            title: "Test".to_string(),
            content: "Test news".to_string(),
            url: "https://example.com".to_string(),
            published_at: chrono::Utc::now().to_rfc3339(),
            author: "test".to_string(),
        };
        feed.add_item(item).unwrap();
        assert_eq!(feed.items.len(), 1);
    }

    #[test]
    fn test_empty_title_rejected() {
        let mut feed = NewsFeed::new();
        let item = NewsItem {
            id: "NEWS-1".to_string(),
            title: "".to_string(),
            content: "Test".to_string(),
            url: "https://example.com".to_string(),
            published_at: chrono::Utc::now().to_rfc3339(),
            author: "test".to_string(),
        };
        assert!(feed.add_item(item).is_err());
    }

    #[test]
    fn test_persistence() {
        let mut feed = NewsFeed::new();
        let item = NewsItem {
            id: "NEWS-1".to_string(),
            title: "Test".to_string(),
            content: "Test news".to_string(),
            url: "https://example.com".to_string(),
            published_at: chrono::Utc::now().to_rfc3339(),
            author: "test".to_string(),
        };
        feed.add_item(item).unwrap();
        let path = PathBuf::from("/tmp/test-arch-news.json");
        feed.save_to(&path).unwrap();
        let feed2 = NewsFeed::load_from(&path).unwrap();
        assert_eq!(feed2.items.len(), 1);
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn test_empty_url_rejected() {
        let mut feed = NewsFeed::new();
        let item = NewsItem {
            id: "NEWS-1".to_string(),
            title: "Test".to_string(),
            content: "Test news".to_string(),
            url: "".to_string(),
            published_at: chrono::Utc::now().to_rfc3339(),
            author: "test".to_string(),
        };
        assert!(feed.add_item(item).is_err());
    }

    #[test]
    fn test_remove_item() {
        let mut feed = NewsFeed::new();
        let item = NewsItem {
            id: "NEWS-1".to_string(),
            title: "Test".to_string(),
            content: "Test news".to_string(),
            url: "https://example.com".to_string(),
            published_at: chrono::Utc::now().to_rfc3339(),
            author: "test".to_string(),
        };
        feed.add_item(item).unwrap();
        let removed = feed.remove_item("NEWS-1");
        assert!(removed.is_some());
        assert_eq!(feed.items.len(), 0);
    }

    #[test]
    fn test_get_item() {
        let mut feed = NewsFeed::new();
        let item = NewsItem {
            id: "NEWS-1".to_string(),
            title: "Test".to_string(),
            content: "Test news".to_string(),
            url: "https://example.com".to_string(),
            published_at: chrono::Utc::now().to_rfc3339(),
            author: "test".to_string(),
        };
        feed.add_item(item).unwrap();
        let retrieved = feed.get_item("NEWS-1");
        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap().title, "Test");
    }

    #[test]
    fn test_get_nonexistent_item() {
        let feed = NewsFeed::new();
        let retrieved = feed.get_item("NONEXISTENT");
        assert!(retrieved.is_none());
    }

    #[test]
    fn test_list_recent() {
        let mut feed = NewsFeed::new();
        for i in 0..5 {
            let item = NewsItem {
                id: format!("NEWS-{}", i),
                title: format!("Test {}", i),
                content: "Test news".to_string(),
                url: "https://example.com".to_string(),
                published_at: chrono::Utc::now().to_rfc3339(),
                author: "test".to_string(),
            };
            feed.add_item(item).unwrap();
        }
        let recent = feed.list_recent(3);
        assert_eq!(recent.len(), 3);
    }

    #[test]
    fn test_state_path_default() {
        let path = NewsFeed::state_path();
        assert!(path.to_string_lossy().contains("sigmaos"));
        assert!(path.to_string_lossy().contains("arch-news.json"));
    }

    #[test]
    fn test_multiple_items() {
        let mut feed = NewsFeed::new();
        for i in 0..10 {
            let item = NewsItem {
                id: format!("NEWS-{}", i),
                title: format!("Test {}", i),
                content: "Test news".to_string(),
                url: "https://example.com".to_string(),
                published_at: chrono::Utc::now().to_rfc3339(),
                author: "test".to_string(),
            };
            feed.add_item(item).unwrap();
        }
        assert_eq!(feed.items.len(), 10);
    }
}
