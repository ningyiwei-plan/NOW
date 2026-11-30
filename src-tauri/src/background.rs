//! Local background-image support for the appearance settings.
//!
//! The user picks an image from disk; the file is copied into
//! `{app_data_dir}/backgrounds` (one file at a time) and served to the
//! webviews as a `data:` URL. No network access and no image processing are
//! involved — the CSS layer handles scaling and the dim overlay.

use std::path::{Path, PathBuf};

/// Upper bound for a background image. Keeps the base64 payload (≈ 4/3 of the
/// file size) reasonable for IPC and memory use in every webview.
pub const MAX_BYTES: u64 = 12 * 1024 * 1024;

const ALLOWED_EXTENSIONS: &[&str] = &["png", "jpg", "jpeg", "webp", "bmp", "gif"];

/// Validate an image path selected by the user and return its lower-case
/// extension. Errors are user-facing (the frontend logs them verbatim).
pub fn validate_source(path: &Path) -> Result<String, String> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .ok_or_else(|| "image file has no extension".to_string())?;
    if !ALLOWED_EXTENSIONS.contains(&ext.as_str()) {
        return Err(format!("unsupported image type: .{ext}"));
    }
    let meta = std::fs::metadata(path).map_err(|e| format!("cannot read image: {e}"))?;
    if !meta.is_file() {
        return Err("the selected path is not a file".to_string());
    }
    if meta.len() == 0 {
        return Err("the selected image is empty".to_string());
    }
    if meta.len() > MAX_BYTES {
        return Err(format!(
            "image is too large (max {} MB)",
            MAX_BYTES / (1024 * 1024)
        ));
    }
    Ok(ext)
}

/// Return a safe plain file name for a stored background, rejecting path
/// separators and `..` so a hand-edited setting cannot escape the directory.
pub fn safe_file_name(name: &str) -> Option<&str> {
    let trimmed = name.trim();
    if trimmed.is_empty() || trimmed == "." || trimmed == ".." {
        return None;
    }
    if trimmed.contains(['/', '\\']) || trimmed.contains('\0') {
        return None;
    }
    Some(trimmed)
}

/// Copy `src` into `dir` as the single active background. Older backgrounds are
/// removed first. Returns the new file name.
pub fn import(src: &Path, dir: &Path, prefix: &str) -> Result<String, String> {
    let ext = validate_source(src)?;
    std::fs::create_dir_all(dir).map_err(|e| format!("cannot create image directory: {e}"))?;
    clear(dir);

    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let file_name = format!("{prefix}-{stamp}.{ext}");
    let dest = dir.join(&file_name);
    std::fs::copy(src, &dest).map_err(|e| format!("cannot copy image: {e}"))?;
    log::info!("[background] imported image {}", dest.display());
    Ok(file_name)
}

/// Remove every stored background image.
pub fn clear(dir: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.filter_map(|e| e.ok()) {
        let path = entry.path();
        let is_image = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|ext| ALLOWED_EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str()))
            .unwrap_or(false);
        if is_image {
            let _ = std::fs::remove_file(&path);
        }
    }
}

/// Resolve a stored background file name to its absolute path if it exists.
pub fn resolve(dir: &Path, file_name: &str) -> Option<PathBuf> {
    let name = safe_file_name(file_name)?;
    let path = dir.join(name);
    path.is_file().then_some(path)
}

/// Read a stored background as a CSS-ready `data:` URL.
pub fn data_url(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("cannot read background: {e}"))?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err("stored background is too large".to_string());
    }
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .unwrap_or_default();
    Ok(format!(
        "data:{};base64,{}",
        mime_for(&ext),
        encode_base64(&bytes)
    ))
}

pub fn mime_for(ext: &str) -> &'static str {
    match ext {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "bmp" => "image/bmp",
        "gif" => "image/gif",
        _ => "application/octet-stream",
    }
}

/// Encode bytes as standard base64 without line breaks. Implemented locally to
/// avoid pulling an extra dependency into the bundle for a single call site.
pub fn encode_base64(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = chunk.get(1).copied().unwrap_or(0) as u32;
        let b2 = chunk.get(2).copied().unwrap_or(0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 0x3f) as usize] as char);
        out.push(TABLE[((n >> 12) & 0x3f) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((n >> 6) & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(n & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        // Keep test fixtures inside the crate's target directory: system temp
        // folders are not writable in every sandboxed CI environment.
        let base = std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join("target")
            .join("test-tmp");
        let dir = base.join(format!(
            "now-background-{}-{tag}-{nanos}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn base64_matches_rfc4648_vectors() {
        for (input, expected) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
            ("fooba", "Zm9vYmE="),
            ("foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(encode_base64(input.as_bytes()), expected, "input {input:?}");
        }
        assert_eq!(encode_base64(&[0x00]), "AA==");
        assert_eq!(encode_base64(&[0xff, 0xfe, 0xfd]), "//79");
    }

    #[test]
    fn import_replaces_previous_background() {
        let dir = temp_dir("import");
        let source_a = dir.join("a.png");
        let source_b = dir.join("b.jpg");
        std::fs::write(&source_a, b"first").unwrap();
        std::fs::write(&source_b, b"second").unwrap();
        let images = dir.join("backgrounds");

        let first = import(&source_a, &images, "bg").unwrap();
        assert!(first.ends_with(".png"));
        assert!(resolve(&images, &first).is_some());

        let second = import(&source_b, &images, "bg").unwrap();
        assert!(second.ends_with(".jpg"));
        assert!(resolve(&images, &second).is_some());
        assert!(
            resolve(&images, &first).is_none(),
            "previous background must be removed"
        );

        let url = data_url(&resolve(&images, &second).unwrap()).unwrap();
        assert!(url.starts_with("data:image/jpeg;base64,"));
        assert!(url.ends_with("c2Vjb25k"), "content must be second");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rejects_unsupported_or_empty_files() {
        let dir = temp_dir("reject");
        let text = dir.join("note.txt");
        std::fs::write(&text, b"hello").unwrap();
        assert!(validate_source(&text).is_err());

        let empty = dir.join("empty.png");
        std::fs::write(&empty, b"").unwrap();
        assert!(validate_source(&empty).is_err());

        assert!(validate_source(&dir.join("missing.png")).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn safe_file_names_reject_traversal() {
        assert_eq!(safe_file_name("bg-1.png"), Some("bg-1.png"));
        assert_eq!(safe_file_name(" ../etc/passwd"), None);
        assert_eq!(safe_file_name("..\\evil.png"), None);
        assert_eq!(safe_file_name(""), None);
    }

    #[test]
    fn clear_removes_only_images() {
        let dir = temp_dir("clear");
        std::fs::write(dir.join("bg-1.png"), b"x").unwrap();
        std::fs::write(dir.join("bg-2.webp"), b"x").unwrap();
        std::fs::write(dir.join("notes.txt"), b"x").unwrap();
        clear(&dir);
        assert!(!dir.join("bg-1.png").exists());
        assert!(!dir.join("bg-2.webp").exists());
        assert!(dir.join("notes.txt").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
