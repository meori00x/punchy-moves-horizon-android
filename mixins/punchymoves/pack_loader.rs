//! Lightweight resource-pack animation & face manifest loader (pure `std`).
//!
//! Scans `config/punchymoves/animations/` and `resourcepacks/` for JSON
//! manifests describing custom emotes, idle/action animations, and face layers.
//! No copyrighted animation data is bundled.

use std::fs;
use std::path::{Path, PathBuf};

/// Metadata for a single animation or emote loaded from a pack manifest.
#[derive(Debug, Clone)]
pub struct LoadedAnimation {
    pub id: String,
    pub display_name: String,
    pub duration_secs: f32,
    pub looping: bool,
    pub source: PathBuf,
}

/// Scans standard Horizon directories for `*.json` animation manifests.
pub fn scan_animation_manifests() -> Vec<LoadedAnimation> {
    let mut found = Vec::new();
    let roots = [
        PathBuf::from("config").join("punchymoves").join("animations"),
        PathBuf::from("resourcepacks"),
    ];
    for root in &roots {
        if root.is_dir() {
            scan_dir(root, 0, &mut found);
        }
    }
    found
}

fn scan_dir(dir: &Path, depth: usize, out: &mut Vec<LoadedAnimation>) {
    if depth > 4 {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            scan_dir(&path, depth + 1, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("json") {
            let path_str = path.to_string_lossy();
            if path_str.contains("punchymoves") || path_str.contains("animation") || path_str.contains("emote") {
                if let Ok(text) = fs::read_to_string(&path) {
                    if let Some(anim) = parse_manifest(&text, &path) {
                        out.push(anim);
                    }
                }
            }
        }
    }
}

/// Minimal field extractor for `"id"`, `"name"`, `"duration"`, and `"loop"`.
fn parse_manifest(text: &str, path: &Path) -> Option<LoadedAnimation> {
    let id = extract_string(text, "id").or_else(|| {
        path.file_stem()
            .and_then(|s| s.to_str())
            .map(|s| s.to_string())
    })?;
    let display_name = extract_string(text, "name").unwrap_or_else(|| id.clone());
    let duration_secs = extract_number(text, "duration").unwrap_or(1.0).max(0.1);
    let looping = extract_bool(text, "loop").unwrap_or(true);
    Some(LoadedAnimation {
        id,
        display_name,
        duration_secs,
        looping,
        source: path.to_path_buf(),
    })
}

fn extract_string(text: &str, key: &str) -> Option<String> {
    let needle = format!("\"{}\"", key);
    let idx = text.find(&needle)?;
    let rest = text[idx + needle.len()..].trim_start();
    let rest = rest.strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn extract_number(text: &str, key: &str) -> Option<f32> {
    let needle = format!("\"{}\"", key);
    let idx = text.find(&needle)?;
    let rest = text[idx + needle.len()..].trim_start();
    let rest = rest.strip_prefix(':')?.trim_start();
    let end = rest
        .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-'))
        .unwrap_or(rest.len());
    rest[..end].parse::<f32>().ok()
}

fn extract_bool(text: &str, key: &str) -> Option<bool> {
    let needle = format!("\"{}\"", key);
    let idx = text.find(&needle)?;
    let rest = text[idx + needle.len()..].trim_start();
    let rest = rest.strip_prefix(':')?.trim_start();
    if rest.starts_with("true") {
        Some(true)
    } else if rest.starts_with("false") {
        Some(false)
    } else {
        None
    }
}
