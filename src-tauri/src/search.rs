use crate::workspace::{is_link, Result, Scope, Workspace};
use serde::Serialize;
use std::{fs, sync::atomic::Ordering};
use walkdir::WalkDir;

#[derive(Serialize, Clone)]
pub struct Hit {
    pub path: String,
    pub line: usize,
    pub text: String,
}

#[derive(Serialize)]
pub struct Matches {
    pub hits: Vec<Hit>,
    pub truncated: bool,
    pub skipped: usize,
}

pub fn search(
    ws: &Workspace,
    scope: &Scope,
    ticket: u64,
    query: &str,
    names: bool,
    exclude: &[String],
    report: impl Fn(&[Hit]),
) -> Result<Matches> {
    let root = ws.resolve(scope, "", false)?;
    let needle = query.to_lowercase();
    let mut result = Matches {
        hits: Vec::new(),
        truncated: false,
        skipped: 0,
    };
    if needle.trim().is_empty() {
        return Ok(result);
    }
    let stopped = || ws.search.load(Ordering::Relaxed) != ticket;
    let mut sent = 0;
    let mut last = std::time::Instant::now();
    let iter = WalkDir::new(&root)
        .follow_links(false)
        .sort_by_key(|entry| match entry.file_name().to_str() {
            Some("include" | "zephyr" | "src" | "firmware") => 0,
            _ if entry.file_type().is_file() => 1,
            _ => 2,
        })
        .into_iter()
        .filter_entry(|entry| {
            if entry.depth() == 0 {
                return true;
            }
            let file = entry.file_name().to_string_lossy();
            if entry.file_type().is_dir()
                && matches!(
                    file.as_ref(),
                    ".git"
                        | ".venv"
                        | "build"
                        | "node_modules"
                        | ".west"
                        | ".cache"
                        | "target"
                        | "__pycache__"
                )
            {
                return false;
            }
            !entry.file_type().is_symlink()
                && (!entry.file_type().is_dir() || entry.metadata().is_ok_and(|m| !is_link(&m)))
        });
    for entry in iter {
        if stopped() {
            return Err("检索已取消".into());
        }
        let Ok(entry) = entry else {
            result.skipped += 1;
            continue;
        };
        if !entry.file_type().is_file() {
            continue;
        }
        let path = entry
            .path()
            .strip_prefix(&root)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        if names {
            if path.to_lowercase().contains(&needle) {
                result.hits.push(Hit {
                    path,
                    line: 1,
                    text: String::new(),
                });
            }
        } else {
            if exclude.contains(&path) {
                continue;
            }
            let Ok(meta) = entry.metadata() else {
                result.skipped += 1;
                continue;
            };
            if meta.len() > 8 * 1024 * 1024 || is_link(&meta) {
                result.skipped += 1;
                continue;
            }
            let Ok(data) = fs::read_to_string(entry.path()) else {
                result.skipped += 1;
                continue;
            };
            if data.contains('\0') {
                continue;
            }
            for (i, line) in data.lines().enumerate() {
                if i % 512 == 0 && stopped() {
                    return Err("检索已取消".into());
                }
                if line.to_lowercase().contains(&needle) {
                    result.hits.push(Hit {
                        path: path.clone(),
                        line: i + 1,
                        text: line.trim().chars().take(280).collect(),
                    });
                    if result.hits.len() == 300 {
                        break;
                    }
                }
            }
        }
        if result.hits.len() > sent
            && (sent == 0 || result.hits.len() - sent >= 16 || last.elapsed().as_millis() > 120)
        {
            report(&result.hits[sent..]);
            sent = result.hits.len();
            last = std::time::Instant::now();
        }
        if result.hits.len() == 300 {
            result.truncated = true;
            break;
        }
    }
    Ok(result)
}
