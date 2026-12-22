use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::tabs::{extract_host, is_http_url};

pub const MAX_HISTORY: usize = 1000;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Bookmark {
    pub id: u64,
    pub title: String,
    pub url: String,
    pub icon_file: Option<String>,
    pub created_at: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct HistoryEntry {
    pub id: u64,
    pub title: String,
    pub url: String,
    pub icon_file: Option<String>,
    pub visited_at: u64,
}

pub struct Store {
    base_dir: PathBuf,
    pub bookmarks: Vec<Bookmark>,
    pub history: Vec<HistoryEntry>,
    next_id: u64,
}

pub fn data_dir() -> PathBuf {
    if let Ok(local) = std::env::var("LOCALAPPDATA")
        && !local.trim().is_empty()
    {
        return PathBuf::from(local).join("RustBrow");
    }
    PathBuf::from(".rustbrow-data")
}

pub fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

impl Store {
    pub fn open(base_dir: PathBuf) -> Self {
        let _ = fs::create_dir_all(&base_dir);
        let bookmarks: Vec<Bookmark> = load_json_or_default(&base_dir.join("bookmarks.json"));
        let history: Vec<HistoryEntry> = load_json_or_default(&base_dir.join("history.json"));
        let max_b = bookmarks.iter().map(|b| b.id).max().unwrap_or(0);
        let max_h = history.iter().map(|h| h.id).max().unwrap_or(0);
        Self {
            base_dir,
            bookmarks,
            history,
            next_id: max_b.max(max_h) + 1,
        }
    }

    pub fn favicons_dir(&self) -> PathBuf {
        self.base_dir.join("favicons")
    }

    pub fn webview_data_dir(&self) -> PathBuf {
        self.base_dir.join("webview2")
    }

    pub fn is_bookmarked(&self, url: &str) -> bool {
        self.bookmarks.iter().any(|b| b.url == url)
    }

    /// Returns true if added, false if removed.
    pub fn toggle_bookmark(&mut self, title: &str, url: &str, icon_file: Option<String>) -> bool {
        if let Some(pos) = self.bookmarks.iter().position(|b| b.url == url) {
            self.bookmarks.remove(pos);
            self.save_bookmarks();
            return false;
        }
        let id = self.next_id;
        self.next_id += 1;
        self.bookmarks.push(Bookmark {
            id,
            title: title.trim().to_string(),
            url: url.to_string(),
            icon_file,
            created_at: now_unix(),
        });
        self.save_bookmarks();
        true
    }

    pub fn delete_bookmark(&mut self, id: u64) -> bool {
        let before = self.bookmarks.len();
        self.bookmarks.retain(|b| b.id != id);
        if self.bookmarks.len() != before {
            self.save_bookmarks();
            true
        } else {
            false
        }
    }

    pub fn record_history(&mut self, title: &str, url: &str, icon_file: Option<String>) {
        if !is_http_url(url) {
            return;
        }
        let ts = now_unix();
        let clean_title = if title.trim().is_empty() {
            url.to_string()
        } else {
            title.trim().to_string()
        };

        if let Some(first) = self.history.first_mut()
            && first.url == url
        {
            first.title = clean_title;
            first.visited_at = ts;
            if icon_file.is_some() {
                first.icon_file = icon_file;
            }
            self.save_history();
            return;
        }

        let id = self.next_id;
        self.next_id += 1;
        self.history.insert(
            0,
            HistoryEntry {
                id,
                title: clean_title,
                url: url.to_string(),
                icon_file,
                visited_at: ts,
            },
        );
        if self.history.len() > MAX_HISTORY {
            self.history.truncate(MAX_HISTORY);
        }
        self.save_history();
    }

    pub fn delete_history(&mut self, id: u64) -> bool {
        let before = self.history.len();
        self.history.retain(|h| h.id != id);
        if self.history.len() != before {
            self.save_history();
            true
        } else {
            false
        }
    }

    pub fn clear_history(&mut self) {
        self.history.clear();
        self.save_history();
    }

    pub fn update_icon_for_host(&mut self, host: &str, icon_file: &str) {
        let target = host.to_ascii_lowercase();
        let mut b_changed = false;
        for b in &mut self.bookmarks {
            if extract_host(&b.url).as_deref() == Some(target.as_str())
                && b.icon_file.as_deref() != Some(icon_file)
            {
                b.icon_file = Some(icon_file.to_string());
                b_changed = true;
            }
        }
        let mut h_changed = false;
        for h in &mut self.history {
            if extract_host(&h.url).as_deref() == Some(target.as_str())
                && h.icon_file.as_deref() != Some(icon_file)
            {
                h.icon_file = Some(icon_file.to_string());
                h_changed = true;
            }
        }
        if b_changed {
            self.save_bookmarks();
        }
        if h_changed {
            self.save_history();
        }
    }

    pub fn flush(&self) {
        self.save_bookmarks();
        self.save_history();
    }

    fn save_bookmarks(&self) {
        write_json_atomic(&self.base_dir.join("bookmarks.json"), &self.bookmarks);
    }

    fn save_history(&self) {
        write_json_atomic(&self.base_dir.join("history.json"), &self.history);
    }
}

fn load_json_or_default<T: for<'de> Deserialize<'de> + Default>(path: &Path) -> T {
    let raw = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(_) => return T::default(),
    };
    match serde_json::from_str::<T>(&raw) {
        Ok(val) => val,
        Err(err) => {
            eprintln!("RustBrow: gagal membaca {:?} ({err}), reset ke kosong.", path);
            let backup = path.with_extension("json.bak");
            let _ = fs::rename(path, backup);
            T::default()
        }
    }
}

fn write_json_atomic<T: Serialize>(path: &Path, value: &T) {
    let Ok(bytes) = serde_json::to_vec_pretty(value) else {
        return;
    };
    let tmp = path.with_extension("json.tmp");
    if fs::write(&tmp, bytes).is_ok() {
        // On Windows fs::rename fails if destination exists on some versions; remove first if needed.
        if fs::rename(&tmp, path).is_err() {
            let _ = fs::remove_file(path);
            let _ = fs::rename(&tmp, path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("rustbrow_test_{name}_{}", now_unix()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn persists_bookmarks_and_history_and_recovers_corrupt_json() {
        let dir = temp_dir("persist");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("bookmarks.json"), "{not-valid-json").unwrap();

        let mut store = Store::open(dir.clone());
        assert!(store.bookmarks.is_empty());
        assert!(dir.join("bookmarks.json.bak").exists());

        assert!(store.toggle_bookmark("Rust", "https://www.rust-lang.org", Some("abc.png".into())));
        store.record_history("Rust", "https://www.rust-lang.org", Some("abc.png".into()));
        store.record_history("Tab Baru", "rustbrow://newtab", None);
        assert_eq!(store.history.len(), 1);

        let reopened = Store::open(dir.clone());
        assert_eq!(reopened.bookmarks.len(), 1);
        assert_eq!(reopened.bookmarks[0].icon_file.as_deref(), Some("abc.png"));
        assert_eq!(reopened.history.len(), 1);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn deduplicates_consecutive_history_and_updates_host_icon() {
        let dir = temp_dir("dedup");
        let mut store = Store::open(dir.clone());
        store.record_history("Old", "https://example.com/a", None);
        store.record_history("New", "https://example.com/a", None);
        assert_eq!(store.history.len(), 1);
        assert_eq!(store.history[0].title, "New");

        store.update_icon_for_host("example.com", "host.ico");
        assert_eq!(store.history[0].icon_file.as_deref(), Some("host.ico"));

        let _ = fs::remove_dir_all(&dir);
    }
}
