use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    fs,
    path::{Component, Path, PathBuf},
    sync::{
        atomic::{AtomicU64, Ordering},
        RwLock,
    },
};

pub type Result<T> = std::result::Result<T, String>;
pub fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct Scope {
    pub root: String,
    pub source: bool,
}

#[derive(Default)]
struct Roots {
    project: Option<Scope>,
    source: Option<Scope>,
}

#[derive(Default)]
pub struct Workspace {
    roots: RwLock<Roots>,
    trusted: RwLock<HashSet<String>>,
    pub search: AtomicU64,
}

pub fn canonical(path: &Path) -> Result<PathBuf> {
    if !path.is_absolute() {
        return Err("请输入绝对路径".into());
    }
    dunce::canonicalize(path).map_err(err)
}

pub fn source_root(path: &Path) -> bool {
    path.join("include/zephyr").is_dir() && path.join("VERSION").is_file()
}

fn below(path: &Path, root: &Path) -> bool {
    Path::new(&path.to_string_lossy().to_lowercase())
        .starts_with(root.to_string_lossy().to_lowercase())
}

impl Workspace {
    pub fn activate(&self, path: &str, source: bool) -> Result<Option<Scope>> {
        let next = if path.trim().is_empty() {
            None
        } else {
            let root = canonical(Path::new(path.trim()))?;
            if !root.is_dir() || root.parent().is_none() {
                return Err("请选择有效的子目录，不能打开整个磁盘".into());
            }
            if source && !source_root(&root) {
                return Err("源码目录缺少 VERSION 或 include/zephyr".into());
            }
            fs::read_dir(&root).map_err(err)?;
            Some(Scope {
                root: root.to_str().ok_or("不支持此路径编码")?.into(),
                source,
            })
        };
        let mut roots = self.roots.write().map_err(err)?;
        if source {
            roots.source = next.clone()
        } else {
            roots.project = next.clone()
        }
        self.search.fetch_add(1, Ordering::SeqCst);
        Ok(next)
    }

    pub fn set_trusted(&self, path: &str, trusted: bool) -> Result<()> {
        let target = canonical(Path::new(path.trim()))?;
        let roots = self.roots.read().map_err(err)?;
        let active = roots.project.as_ref().ok_or("当前未打开工程")?;
        let active_path = canonical(Path::new(&active.root))?;
        if !active_path
            .to_string_lossy()
            .eq_ignore_ascii_case(&target.to_string_lossy())
        {
            return Err("只能修改当前打开工程的信任状态".into());
        }
        drop(roots);
        let key = active_path.to_string_lossy().to_lowercase();
        let mut trusted_roots = self.trusted.write().map_err(err)?;
        if trusted {
            trusted_roots.insert(key);
        } else {
            trusted_roots.remove(&key);
        }
        Ok(())
    }

    pub fn is_trusted(&self, scope: &Scope) -> bool {
        let Ok(roots) = self.roots.read() else {
            return false;
        };
        if roots.project.as_ref() != Some(scope) {
            return false;
        }
        let Ok(trusted) = self.trusted.read() else {
            return false;
        };
        trusted.contains(&scope.root.to_lowercase())
    }

    pub fn trusted_project(&self) -> Option<Scope> {
        let roots = self.roots.read().ok()?;
        let project = roots.project.clone()?;
        let trusted = self.trusted.read().ok()?;
        if trusted.contains(&project.root.to_lowercase()) {
            Some(project)
        } else {
            None
        }
    }

    pub fn active_project(&self) -> Result<Scope> {
        self.roots
            .read()
            .map_err(err)?
            .project
            .clone()
            .ok_or_else(|| "请先打开工程".into())
    }

    // Check both the scope identity and the actual location. Never follow a junction on writes.
    pub fn resolve(&self, scope: &Scope, relative: &str, write: bool) -> Result<PathBuf> {
        let roots = self.roots.read().map_err(err)?;
        let active = if scope.source {
            &roots.source
        } else {
            &roots.project
        };
        if active.as_ref() != Some(scope) {
            return Err("目录已切换，请刷新".into());
        }
        if write && (scope.source || relative.is_empty()) {
            return Err("目录只读或为工程根".into());
        }
        let root = Path::new(&scope.root);
        let mut current = canonical(root)?;
        if current != root {
            return Err("工程目录已改变，请重新打开".into());
        }
        if !relative.is_empty() {
            for part in relative.split('/') {
                check_name(part)?;
                current.push(part);
                if is_link(&fs::symlink_metadata(&current).map_err(err)?) {
                    return Err("不允许通过链接或目录联接访问文件".into());
                }
            }
        }
        if write {
            check_protected(&roots, &current)?;
        }
        Ok(current)
    }

    pub fn destination(&self, scope: &Scope, path: &str) -> Result<PathBuf> {
        if scope.source {
            return Err("Zephyr 源码只读".into());
        }
        let (parent, name) = path.rsplit_once('/').unwrap_or(("", path));
        if path.starts_with('/') {
            return Err("需要相对路径".into());
        }
        check_name(name)?;
        let target = self.resolve(scope, parent, false)?.join(name);
        check_protected(&*self.roots.read().map_err(err)?, &target)?;
        if fs::symlink_metadata(&target).is_ok() {
            return Err("同名文件或目录已存在".into());
        }
        Ok(target)
    }
}

fn check_protected(roots: &Roots, path: &Path) -> Result<()> {
    if let Some(source) = &roots.source {
        let src = Path::new(&source.root);
        if below(path, src) || below(src, path) {
            return Err("不能改动已关联的 Zephyr 源码目录".into());
        }
    }
    Ok(())
}

pub(crate) fn check_name(s: &str) -> Result<()> {
    let base = s.split('.').next().unwrap_or("").trim_end().to_uppercase();
    if s.is_empty()
        || s.ends_with(['.', ' '])
        || s.contains(['\\', '/', ':', '<', '>', '"', '|', '?', '*'])
        || s.chars().any(char::is_control)
        || !matches!(Path::new(s).components().next(), Some(Component::Normal(_)))
        || matches!(
            base.as_str(),
            "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
        )
        || base
            .strip_prefix("COM")
            .or_else(|| base.strip_prefix("LPT"))
            .is_some_and(|n| n.len() == 1 && n.as_bytes()[0].is_ascii_digit())
    {
        return Err(format!("无效的文件或目录名称：{s}"));
    }
    Ok(())
}

pub fn is_link(meta: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        meta.file_attributes() & 0x400 != 0
    }
    #[cfg(not(windows))]
    {
        meta.is_symlink()
    }
}

#[derive(Serialize)]
pub struct Entry {
    name: String,
    dir: bool,
}
pub fn list(path: &Path) -> Result<Vec<Entry>> {
    let mut items = Vec::new();
    for e in fs::read_dir(path).map_err(err)? {
        let entry = e.map_err(err)?;
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        if name == ".git" {
            continue;
        }
        let Ok(meta) = fs::symlink_metadata(entry.path()) else {
            continue;
        };
        if !is_link(&meta) {
            items.push(Entry {
                name,
                dir: meta.is_dir(),
            });
        }
    }
    items.sort_by_cached_key(|e| (!e.dir, e.name.to_lowercase()));
    Ok(items)
}

pub fn mutate(ws: &Workspace, scope: &Scope, action: &str, path: &str, to: &str) -> Result<()> {
    match action {
        "file" => fs::File::create_new(ws.destination(scope, path)?)
            .map(|_| ())
            .map_err(err),
        "folder" => fs::create_dir(ws.destination(scope, path)?).map_err(err),
        "rename" => {
            fs::rename(ws.resolve(scope, path, true)?, ws.destination(scope, to)?).map_err(err)
        }
        "delete" => {
            let target = ws.resolve(scope, path, true)?;
            if target.is_dir() {
                fs::remove_dir(target)
            } else {
                fs::remove_file(target)
            }
            .map_err(err)
        }
        _ => Err("不支持的文件操作".into()),
    }
}
