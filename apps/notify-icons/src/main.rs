//! Map every freedesktop icon name to the best local file, as one JSON object.
//!
//! Port of the Quickshell `notify-icons.py`: the theme order comes from the
//! current gsettings theme and its Inherits= chain, `Directories=` gives the
//! subdirectory order, and sizes are preferred exact, scalable, larger, then
//! smaller — downscaling reads better than upscaling.

use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const PIXMAPS: &str = "/usr/share/pixmaps";
const EXTS: [&str; 3] = ["png", "svg", "xpm"];

fn data_dirs() -> Vec<PathBuf> {
    let home = std::env::var("HOME").unwrap_or_default();
    let mut dirs = vec![
        PathBuf::from(format!("{home}/.local/share")),
        PathBuf::from(format!("{home}/.icons")),
    ];
    let raw = std::env::var("XDG_DATA_DIRS")
        .unwrap_or_else(|_| "/usr/local/share:/usr/share".into());
    dirs.extend(raw.split(':').filter(|dir| !dir.is_empty()).map(PathBuf::from));

    let mut seen = HashSet::new();
    dirs.retain(|dir| dir.is_dir() && seen.insert(dir.clone()));
    dirs
}

/// One key out of an index/desktop file; the key is passed in because
/// `index.theme` has several and its own name is none of them.
fn read_ini(path: &Path, key: &str) -> String {
    let Ok(bytes) = fs::read(path) else { return String::new() };
    let text = String::from_utf8_lossy(&bytes);
    let prefix = format!("{key}=");
    for line in text.lines() {
        let line = line.trim();
        if let Some(value) = line.strip_prefix(&prefix) {
            return value.trim().to_string();
        }
    }
    String::new()
}

fn current_theme() -> String {
    let Ok(out) = Command::new("gsettings")
        .args(["get", "org.gnome.desktop.interface", "icon-theme"])
        .output()
    else {
        return String::new();
    };
    String::from_utf8_lossy(&out.stdout)
        .trim()
        .trim_matches(['\'', '"'])
        .to_string()
}

fn theme_dirs(name: &str) -> Vec<PathBuf> {
    data_dirs()
        .into_iter()
        .map(|dir| dir.join("icons").join(name))
        .filter(|dir| dir.is_dir())
        .collect()
}

/// Current theme, then its Inherits= chain, then every other installed theme
/// alphabetically, with hicolor last.
fn theme_order() -> Vec<String> {
    let mut order: Vec<String> = Vec::new();
    let mut queue = VecDeque::from([current_theme()]);
    while let Some(name) = queue.pop_front() {
        if name.is_empty() || order.contains(&name) {
            continue;
        }
        let dirs = theme_dirs(&name);
        if dirs.is_empty() {
            continue;
        }
        order.push(name);
        for inherited in read_ini(&dirs[0].join("index.theme"), "Inherits").split(',') {
            if !inherited.trim().is_empty() {
                queue.push_back(inherited.to_string());
            }
        }
    }

    let mut every: HashSet<String> = HashSet::new();
    for dir in data_dirs() {
        let icons = dir.join("icons");
        let Ok(entries) = fs::read_dir(&icons) else { continue };
        for entry in entries.flatten() {
            if entry.path().join("index.theme").is_file() {
                every.insert(entry.file_name().to_string_lossy().into_owned());
            }
        }
    }
    let mut rest: Vec<String> = every
        .iter()
        .filter(|name| !order.contains(name))
        .cloned()
        .collect();
    rest.sort();
    order.extend(rest);
    if every.contains("hicolor") && !order.iter().any(|name| name == "hicolor") {
        order.push("hicolor".into());
    }
    order
}

/// `Directories=` as the spec defines it, then whatever else is in the theme.
fn subdir_order(theme_dir: &Path) -> Vec<String> {
    let mut listed: Vec<String> = read_ini(&theme_dir.join("index.theme"), "Directories")
        .split(',')
        .map(|dir| dir.trim().to_string())
        .filter(|dir| !dir.is_empty())
        .collect();
    let Ok(entries) = fs::read_dir(theme_dir) else { return listed };
    let mut rest: Vec<String> = entries
        .flatten()
        .filter(|entry| entry.path().is_dir())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| !listed.contains(name))
        .collect();
    rest.sort();
    listed.extend(rest);
    listed
}

fn parse_size(component: &str) -> Option<u32> {
    let (width, height) = component.split_once('x')?;
    if width.is_empty()
        || height.is_empty()
        || !width.bytes().all(|b| b.is_ascii_digit())
        || !height.bytes().all(|b| b.is_ascii_digit())
    {
        return None;
    }
    width.parse().ok()
}

fn split_ext(name: &str) -> Option<(&str, &str)> {
    let (stem, ext) = name.rsplit_once('.')?;
    EXTS.contains(&ext).then_some((stem, ext))
}

/// Every icon under `base`, in subdirectory order, apps/ only.
fn walk(base: &Path, subdirs: &[String], out: &mut Vec<(String, Option<u32>, PathBuf)>) {
    for sub in subdirs {
        let dir = base.join(sub);
        if !dir.is_dir() {
            continue;
        }
        let size = sub.split('/').next().and_then(parse_size);
        // breeze/legacy/mimetypes hold thousands of files that are never a
        // notification icon.
        if !sub.split('/').any(|part| part == "apps") {
            continue;
        }
        let Ok(entries) = fs::read_dir(&dir) else { continue };
        let mut names: Vec<String> = entries
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        for name in names {
            let Some((stem, _)) = split_ext(&name) else { continue };
            // `foo-symbolic` is an outline variant of `foo`; answering the
            // plain name with it looks like a rendering bug.
            if stem.ends_with("-symbolic") {
                continue;
            }
            out.push((stem.to_string(), size, dir.join(&name)));
        }
    }
}

/// Preference: exact, scalable, nearest larger, then largest smaller.
fn tier(size: Option<u32>, wanted: u32) -> (u8, i64) {
    match size {
        Some(size) if size == wanted => (0, 0),
        None => (1, 0),
        Some(size) if size > wanted => (2, size as i64),
        Some(size) => (3, -(size as i64)),
    }
}

fn main() {
    let wanted: u32 = std::env::args()
        .nth(1)
        .and_then(|arg| arg.parse().ok())
        .unwrap_or(40);

    let mut table: HashMap<String, ((u8, i64), PathBuf)> = HashMap::new();
    let mut found = Vec::new();
    for name in theme_order() {
        for theme_dir in theme_dirs(&name) {
            found.clear();
            walk(&theme_dir, &subdir_order(&theme_dir), &mut found);
            for (stem, size, path) in found.drain(..) {
                let rank = tier(size, wanted);
                if table.get(&stem).is_none_or(|(best, _)| rank < *best) {
                    table.insert(stem, (rank, path));
                }
            }
        }
    }

    // /usr/share/pixmaps last: unthemed, but it holds the odd app icon that
    // predates the themes.
    if let Ok(entries) = fs::read_dir(PIXMAPS) {
        let mut names: Vec<String> = entries
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        for name in names {
            let Some((stem, _)) = split_ext(&name) else { continue };
            if stem.ends_with("-symbolic") || table.contains_key(stem) {
                continue;
            }
            table.insert(stem.to_string(), ((9, 0), Path::new(PIXMAPS).join(&name)));
        }
    }

    let out: serde_json::Map<String, serde_json::Value> = table
        .into_iter()
        .map(|(name, (_, path))| (name, path.to_string_lossy().into_owned().into()))
        .collect();
    println!("{}", serde_json::Value::Object(out));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_only_plain_size_directories() {
        assert_eq!(parse_size("48x48"), Some(48));
        assert_eq!(parse_size("256x256"), Some(256));
        assert_eq!(parse_size("48x48@2"), None);
        assert_eq!(parse_size("apps"), None);
        assert_eq!(parse_size("x48"), None);
    }

    #[test]
    fn preference_is_exact_then_scalable_then_close() {
        let wanted = 40;
        let mut ranks = [
            tier(Some(40), wanted),
            tier(None, wanted),
            tier(Some(48), wanted),
            tier(Some(256), wanted),
            tier(Some(32), wanted),
            tier(Some(16), wanted),
        ];
        ranks.sort();
        assert_eq!(
            ranks,
            [
                (0, 0),
                (1, 0),
                (2, 48),
                (2, 256),
                (3, -32),
                (3, -16),
            ]
        );
    }

    #[test]
    fn splits_known_extensions_only() {
        assert_eq!(split_ext("firefox.png"), Some(("firefox", "png")));
        assert_eq!(split_ext("firefox.svg"), Some(("firefox", "svg")));
        assert_eq!(split_ext("firefox.txt"), None);
        assert_eq!(split_ext("firefox"), None);
    }
}
