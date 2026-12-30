//! Only touch marked namespaces. Never recursively remove a user-selected directory.
use crate::{
    storage::{atomic, directory},
    workspace::{canonical, err, is_link, Result},
};
use std::{
    fs,
    path::{Path, PathBuf},
};
use walkdir::WalkDir;

const TAG: &[u8] = b"Sylph IDE cache v1\n";
const WEB: &str = "Sylph-WebView2";
const SENSE: &str = "Sylph-Sense";

fn owned(base: &Path, name: &str) -> Result<PathBuf> {
    let path = base.join(name);
    let marker = path.join(".sylph-cache");
    if !path.try_exists().map_err(err)? {
        fs::create_dir(&path).map_err(err)?;
        atomic(&marker, TAG, true)?;
    }
    let dir = directory(&path, false)?;
    if dir.parent() != Some(base)
        || !crate::build::regular(&marker)
        || fs::read(marker).map_err(err)? != TAG
    {
        return Err(format!(
            "无法确认缓存目录归属，请另选目录 · {}",
            path.display()
        ));
    }
    Ok(dir)
}

pub fn profile(base: &Path) -> Result<PathBuf> {
    owned(base, WEB)
}

pub fn validate(path: &Path) -> Result<PathBuf> {
    let dir = directory(path, true)?;
    if dir.starts_with(crate::storage::root()?.join(".sylph"))
        || dir
            .ancestors()
            .any(|p| p.join("CMakeCache.txt").is_file() || p.join(".sylph-cache").exists())
    {
        return Err("请在配置、构建输出及内部缓存目录之外选择缓存位置".into());
    }
    profile(&dir)?;
    owned(&dir, SENSE)?;
    Ok(dir)
}

pub fn database(base: &Path, key: &str) -> Result<PathBuf> {
    let dir = owned(&owned(base, SENSE)?, key)?;
    let mut p = dir.clone();
    for name in [".cache", "clangd", "index"] {
        p = directory(&p.join(name), true)?;
        if !p.starts_with(&dir) {
            return Err("索引路径超出缓存目录".into());
        }
    }
    Ok(dir)
}

fn usage(path: &Path) -> u64 {
    WalkDir::new(path)
        .into_iter()
        .filter_entry(|e| fs::symlink_metadata(e.path()).is_ok_and(|m| !is_link(&m)))
        .flatten()
        .filter(|e| e.file_type().is_file())
        .filter_map(|e| e.metadata().ok())
        .map(|m| m.len())
        .sum()
}

pub fn measure(base: &Path) -> Result<(u64, u64)> {
    Ok((usage(&owned(base, SENSE)?), usage(&profile(base)?)))
}

pub fn clear(base: &Path) -> Result<()> {
    let scope = owned(base, SENSE)?;
    for item in fs::read_dir(&scope).map_err(err)? {
        let item = item.map_err(err)?;
        let name = item.file_name().to_string_lossy().into_owned();
        if name.len() != 64 || !name.bytes().all(|b| b.is_ascii_hexdigit()) {
            continue;
        }
        let dir = owned(&scope, &name)?;
        let index = dir.join(".cache/clangd/index");
        for p in index.ancestors().take(3) {
            if p.try_exists().map_err(err)?
                && (is_link(&fs::symlink_metadata(p).map_err(err)?) || canonical(p)? != p)
            {
                return Err(format!("拒绝清理链接 · {}", p.display()));
            }
        }
        if index.is_dir() {
            for entry in fs::read_dir(index).map_err(err)? {
                let p = entry.map_err(err)?.path();
                let shard = p
                    .file_stem()
                    .and_then(|n| n.to_str())
                    .and_then(|n| n.rsplit_once('.'))
                    .is_some_and(|(_, id)| {
                        id.len() == 16 && id.bytes().all(|b| b.is_ascii_hexdigit())
                    });
                if shard
                    && p.extension().is_some_and(|ext| ext == "idx")
                    && crate::build::regular(&p)
                {
                    fs::remove_file(p).map_err(err)?;
                }
            }
        }
        let db = dir.join("compile_commands.json");
        if crate::build::regular(&db) {
            fs::remove_file(db).map_err(err)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cleanup_only_removes_owned_shards_and_database() {
        let root = tempfile::tempdir().unwrap();
        let base = canonical(root.path()).unwrap();
        let path = database(&base, &"a".repeat(64)).unwrap();
        let index = path.join(".cache/clangd/index");
        let shard = index.join("main.c.F123456789ABCDEF.idx");
        let other = index.join("not-ours.idx");
        let db = path.join("compile_commands.json");
        for file in [&shard, &other, &db] {
            fs::write(file, "sentinel").unwrap();
        }
        clear(&base).unwrap();
        assert!(!shard.exists() && !db.exists());
        assert_eq!(fs::read_to_string(other).unwrap(), "sentinel");
        let key = "f".repeat(64);
        let foreign = base.join(SENSE).join(&key);
        fs::create_dir(&foreign).unwrap();
        fs::write(foreign.join("compile_commands.json"), "preserve").unwrap();
        assert!(clear(&base).is_err());
        assert!(database(&base, &key).is_err());
        assert!(foreign.join("compile_commands.json").exists());
    }
}
