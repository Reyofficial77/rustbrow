use serde::Serialize;

pub const NEWTAB_URL: &str = "rustbrow://newtab";
pub const BOOKMARKS_URL: &str = "rustbrow://bookmarks";
pub const HISTORY_URL: &str = "rustbrow://history";
pub const SEARCH_URL_PREFIX: &str = "https://duckduckgo.com/?q=";

#[derive(Clone, Debug, Serialize)]
pub struct TabMeta {
    pub id: u64,
    pub url: String,
    pub title: String,
    pub favicon: Option<String>,
    pub loading: bool,
    pub can_go_back: bool,
    pub can_go_forward: bool,
}

pub struct TabManager {
    tabs: Vec<TabMeta>,
    active_id: Option<u64>,
    next_id: u64,
}

impl TabManager {
    pub fn new() -> Self {
        Self {
            tabs: Vec::new(),
            active_id: None,
            next_id: 1,
        }
    }

    pub fn add(&mut self, url: String, title: String) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        self.tabs.push(TabMeta {
            id,
            url,
            title,
            favicon: None,
            loading: false,
            can_go_back: false,
            can_go_forward: false,
        });
        self.active_id = Some(id);
        id
    }

    pub fn remove(&mut self, id: u64) -> Option<u64> {
        let idx = self.tabs.iter().position(|t| t.id == id)?;
        self.tabs.remove(idx);
        if self.active_id == Some(id) {
            self.active_id = if self.tabs.is_empty() {
                None
            } else {
                let next_idx = idx.min(self.tabs.len() - 1);
                Some(self.tabs[next_idx].id)
            };
        }
        self.active_id
    }

    pub fn set_active(&mut self, id: u64) -> bool {
        if self.tabs.iter().any(|t| t.id == id) {
            self.active_id = Some(id);
            true
        } else {
            false
        }
    }

    pub fn active_id(&self) -> Option<u64> {
        self.active_id
    }

    pub fn active(&self) -> Option<&TabMeta> {
        let id = self.active_id?;
        self.tabs.iter().find(|t| t.id == id)
    }

    pub fn get(&self, id: u64) -> Option<&TabMeta> {
        self.tabs.iter().find(|t| t.id == id)
    }

    pub fn get_mut(&mut self, id: u64) -> Option<&mut TabMeta> {
        self.tabs.iter_mut().find(|t| t.id == id)
    }

    pub fn list(&self) -> &[TabMeta] {
        &self.tabs
    }

    pub fn cycle(&mut self, forward: bool) -> Option<u64> {
        if self.tabs.is_empty() {
            return None;
        }
        let cur = self
            .active_id
            .and_then(|id| self.tabs.iter().position(|t| t.id == id))
            .unwrap_or(0);
        let next = if forward {
            (cur + 1) % self.tabs.len()
        } else {
            (cur + self.tabs.len() - 1) % self.tabs.len()
        };
        let next_id = self.tabs[next].id;
        self.active_id = Some(next_id);
        Some(next_id)
    }
}

pub fn is_internal_url(url: &str) -> bool {
    let lower = url.trim().to_ascii_lowercase();
    lower == NEWTAB_URL || lower == BOOKMARKS_URL || lower == HISTORY_URL
}

pub fn is_http_url(url: &str) -> bool {
    let lower = url.trim().to_ascii_lowercase();
    lower.starts_with("http://") || lower.starts_with("https://")
}

pub fn internal_title(url: &str) -> Option<&'static str> {
    match url.trim().to_ascii_lowercase().as_str() {
        NEWTAB_URL => Some("Tab Baru"),
        BOOKMARKS_URL => Some("Bookmarks"),
        HISTORY_URL => Some("History"),
        _ => None,
    }
}

pub fn normalize_input(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Masukkan URL atau kata kunci pencarian.".to_string());
    }

    let lower = trimmed.to_ascii_lowercase();
    if is_internal_url(&lower) {
        return Ok(lower);
    }

    if let Some((scheme, rest)) = lower.split_once("://") {
        if scheme != "http" && scheme != "https" {
            return Err(format!("Skema URL tidak didukung: {scheme}://"));
        }
        let host = rest.split(['/', '?', '#']).next().unwrap_or("");
        if host.is_empty() || host.chars().any(char::is_whitespace) {
            return Err("Format URL tidak valid.".to_string());
        }
        let orig_rest = &trimmed[scheme.len() + 3..];
        return Ok(format!("{scheme}://{orig_rest}"));
    }

    // Reject dangerous non-slash schemes like javascript:, data:, file:, vbscript:
    for blocked in ["javascript:", "data:", "file:", "vbscript:", "about:"] {
        if lower.starts_with(blocked) {
            return Err(format!("Skema {blocked} tidak diizinkan dari address bar."));
        }
    }

    let no_ws = !trimmed.chars().any(char::is_whitespace);
    if no_ws && looks_like_host(trimmed) {
        let host_part = trimmed.split(['/', '?', '#']).next().unwrap_or("");
        let is_local = host_part.eq_ignore_ascii_case("localhost")
            || host_part.to_ascii_lowercase().starts_with("localhost:")
            || is_ipv4_host(host_part);
        let scheme = if is_local { "http" } else { "https" };
        return Ok(format!("{scheme}://{trimmed}"));
    }

    Ok(format!("{SEARCH_URL_PREFIX}{}", url_encode_query(trimmed)))
}

fn looks_like_host(input: &str) -> bool {
    let host_port = input.split(['/', '?', '#']).next().unwrap_or("");
    if host_port.eq_ignore_ascii_case("localhost")
        || host_port.to_ascii_lowercase().starts_with("localhost:")
    {
        return true;
    }
    let host = match host_port.split_once(':') {
        Some((h, p)) if !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()) => h,
        Some(_) => return false,
        None => host_port,
    };
    if is_ipv4_host(host) {
        return true;
    }
    let mut parts = host.split('.');
    let first = match parts.next() {
        Some(p) if !p.is_empty() => p,
        _ => return false,
    };
    let last = match parts.last() {
        Some(p) if !p.is_empty() => p,
        _ => return false,
    };
    !first.starts_with('-')
        && !host.contains("..")
        && host
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
        && last.len() >= 2
        && last.chars().all(|c| c.is_ascii_alphabetic())
}

fn is_ipv4_host(host_port: &str) -> bool {
    let host = host_port.split(':').next().unwrap_or(host_port);
    let octets: Vec<&str> = host.split('.').collect();
    octets.len() == 4
        && octets
            .iter()
            .all(|o| !o.is_empty() && o.parse::<u8>().is_ok())
}

pub fn extract_origin(url: &str) -> Option<String> {
    let trimmed = url.trim();
    let lower = trimmed.to_ascii_lowercase();
    let scheme_end = if lower.starts_with("https://") {
        8
    } else if lower.starts_with("http://") {
        7
    } else {
        return None;
    };
    let scheme = &lower[..scheme_end - 3];
    let rest = &trimmed[scheme_end..];
    let host_port = rest.split(['/', '?', '#']).next()?;
    if host_port.is_empty() {
        return None;
    }
    Some(format!("{scheme}://{host_port}"))
}

pub fn extract_host(url: &str) -> Option<String> {
    let origin = extract_origin(url)?;
    let (_, host_port) = origin.split_once("://")?;
    let host = host_port.split(':').next()?.to_ascii_lowercase();
    if host.is_empty() { None } else { Some(host) }
}

pub fn display_title(title: &str, url: &str) -> String {
    let t = title.trim();
    if !t.is_empty() {
        return t.to_string();
    }
    if let Some(it) = internal_title(url) {
        return it.to_string();
    }
    extract_host(url).unwrap_or_else(|| "Tab Baru".to_string())
}

pub fn url_encode_query(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            b' ' => out.push('+'),
            _ => {
                use std::fmt::Write;
                let _ = write!(out, "%{b:02X}");
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_urls_and_queries() {
        assert_eq!(normalize_input("example.com").unwrap(), "https://example.com");
        assert_eq!(
            normalize_input("https://github.com/madriztra/Madify").unwrap(),
            "https://github.com/madriztra/Madify"
        );
        assert_eq!(normalize_input("localhost:8080").unwrap(), "http://localhost:8080");
        assert_eq!(normalize_input("127.0.0.1:3000/hi").unwrap(), "http://127.0.0.1:3000/hi");
        assert_eq!(
            normalize_input("rust webview2 browser").unwrap(),
            "https://duckduckgo.com/?q=rust+webview2+browser"
        );
        assert_eq!(normalize_input("RUSTBROW://NewTab").unwrap(), NEWTAB_URL);
        assert!(normalize_input("javascript:alert(1)").is_err());
        assert!(normalize_input("file:///C:/Windows").is_err());
        assert!(normalize_input("   ").is_err());
    }

    #[test]
    fn extracts_origin_and_host() {
        assert_eq!(
            extract_origin("https://www.rust-lang.org/learn?x=1"),
            Some("https://www.rust-lang.org".to_string())
        );
        assert_eq!(
            extract_host("http://LOCALHOST:5173/app"),
            Some("localhost".to_string())
        );
        assert_eq!(extract_origin("rustbrow://newtab"), None);
    }

    #[test]
    fn manages_tabs_lifecycle() {
        let mut mgr = TabManager::new();
        let t1 = mgr.add(NEWTAB_URL.into(), "Tab Baru".into());
        let t2 = mgr.add("https://example.com".into(), "Example".into());
        assert_eq!(mgr.active_id(), Some(t2));
        assert_eq!(mgr.cycle(true), Some(t1));
        assert_eq!(mgr.cycle(false), Some(t2));
        assert_eq!(mgr.remove(t2), Some(t1));
        assert_eq!(mgr.remove(t1), None);
    }
}
