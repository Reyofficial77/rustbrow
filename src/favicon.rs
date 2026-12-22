use std::fs;
use std::io::Read;
use std::path::Path;
use std::time::Duration;

pub const MAX_ICON_BYTES: usize = 512 * 1024;
const KNOWN_EXTS: &[&str] = &["png", "ico", "svg", "webp", "jpg", "gif"];

pub fn host_key(host: &str) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for b in host.to_ascii_lowercase().bytes() {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
}

/// Detects safe raster or sanitized SVG icon bytes and returns (mime, extension).
pub fn detect_image_mime(bytes: &[u8]) -> Option<(&'static str, &'static str)> {
    if bytes.is_empty() || bytes.len() > MAX_ICON_BYTES {
        return None;
    }
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Some(("image/png", "png"));
    }
    if bytes.starts_with(b"\x00\x00\x01\x00") {
        return Some(("image/x-icon", "ico"));
    }
    if bytes.starts_with(b"\xFF\xD8\xFF") {
        return Some(("image/jpeg", "jpg"));
    }
    if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        return Some(("image/gif", "gif"));
    }
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Some(("image/webp", "webp"));
    }
    if let Ok(text) = std::str::from_utf8(bytes) {
        let lower = text.trim_start_matches('\u{feff}').trim_start().to_ascii_lowercase();
        let is_svg = (lower.starts_with("<svg") || lower.starts_with("<?xml"))
            && lower.contains("<svg");
        let unsafe_svg = lower.contains("<script")
            || lower.contains("javascript:")
            || lower.contains("<foreignobject")
            || lower.contains("data:text/html")
            || contains_svg_event_handler(&lower);
        if is_svg && !unsafe_svg {
            return Some(("image/svg+xml", "svg"));
        }
    }
    None
}

fn contains_svg_event_handler(lower_svg: &str) -> bool {
    for pattern in [" onload=", " onerror=", " onclick=", " onmouseover=", "\tonload=", "\tonerror="] {
        if lower_svg.contains(pattern) {
            return true;
        }
    }
    false
}

pub fn to_data_uri(bytes: &[u8]) -> Option<String> {
    let (mime, _) = detect_image_mime(bytes)?;
    Some(format!("data:{mime};base64,{}", base64_encode(bytes)))
}

pub fn save_icon_bytes(cache_dir: &Path, host: &str, bytes: &[u8]) -> Option<(String, String)> {
    let (mime, ext) = detect_image_mime(bytes)?;
    let _ = fs::create_dir_all(cache_dir);
    let key = host_key(host);
    for old_ext in KNOWN_EXTS {
        if *old_ext != ext {
            let _ = fs::remove_file(cache_dir.join(format!("{key}.{old_ext}")));
        }
    }
    let filename = format!("{key}.{ext}");
    let path = cache_dir.join(&filename);
    if fs::write(&path, bytes).is_ok() {
        let uri = format!("data:{mime};base64,{}", base64_encode(bytes));
        return Some((filename, uri));
    }
    None
}

pub fn load_cached_icon(cache_dir: &Path, host: &str) -> Option<(String, String)> {
    let key = host_key(host);
    for ext in KNOWN_EXTS {
        let filename = format!("{key}.{ext}");
        let path = cache_dir.join(&filename);
        if let Ok(bytes) = fs::read(&path)
            && let Some(uri) = to_data_uri(&bytes)
        {
            return Some((filename, uri));
        }
    }
    None
}

pub fn load_icon_file(cache_dir: &Path, filename: &str) -> Option<String> {
    if filename.is_empty()
        || filename.contains('/')
        || filename.contains('\\')
        || filename.contains("..")
    {
        return None;
    }
    let bytes = fs::read(cache_dir.join(filename)).ok()?;
    to_data_uri(&bytes)
}

/// Fetches original website icon from <origin>/favicon.ico (fallback <origin>/favicon.png).
pub fn fetch_origin_favicon(origin: &str) -> Option<Vec<u8>> {
    let config = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(4)))
        .build();
    let agent: ureq::Agent = config.into();

    for path in ["/favicon.ico", "/favicon.png"] {
        let url = format!("{origin}{path}");
        let Ok(mut resp) = agent.get(&url).header("User-Agent", "RustBrow/0.1").call() else {
            continue;
        };
        if !resp.status().is_success() {
            continue;
        }
        let mut buf = Vec::new();
        let mut reader = resp.body_mut().as_reader().take((MAX_ICON_BYTES + 1) as u64);
        if reader.read_to_end(&mut buf).is_ok() && detect_image_mime(&buf).is_some() {
            return Some(buf);
        }
    }
    None
}

pub fn base64_encode(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((triple >> 18) & 0x3F) as usize] as char);
        out.push(TABLE[((triple >> 12) & 0x3F) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((triple >> 6) & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(triple & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_magic_bytes_and_rejects_unsafe_svg_or_html() {
        assert_eq!(detect_image_mime(b"\x89PNG\r\n\x1a\n1234"), Some(("image/png", "png")));
        assert_eq!(detect_image_mime(b"\x00\x00\x01\x00\x01\x00"), Some(("image/x-icon", "ico")));
        assert_eq!(
            detect_image_mime(b"<svg xmlns='http://www.w3.org/2000/svg'><circle r='4'/></svg>"),
            Some(("image/svg+xml", "svg"))
        );
        assert_eq!(detect_image_mime(b"<svg onload=alert(1)></svg>"), None);
        assert_eq!(detect_image_mime(b"<svg><script>alert(1)</script></svg>"), None);
        assert_eq!(detect_image_mime(b"<!DOCTYPE html><html>404</html>"), None);
    }

    #[test]
    fn encodes_base64_and_caches_icon() {
        assert_eq!(base64_encode(b"Man"), "TWFu");
        assert_eq!(base64_encode(b"Ma"), "TWE=");
        assert_eq!(base64_encode(b"M"), "TQ==");

        let dir = std::env::temp_dir().join(format!("rustbrow_fav_{}", host_key("test.local")));
        let _ = fs::remove_dir_all(&dir);
        let png = b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR";
        let (file, uri) = save_icon_bytes(&dir, "Example.COM", png).unwrap();
        assert!(uri.starts_with("data:image/png;base64,"));
        let (loaded_file, loaded_uri) = load_cached_icon(&dir, "example.com").unwrap();
        assert_eq!(file, loaded_file);
        assert_eq!(uri, loaded_uri);
        assert!(load_icon_file(&dir, "../secret.png").is_none());
        let _ = fs::remove_dir_all(&dir);
    }
}
