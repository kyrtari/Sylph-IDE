use crate::workspace::{canonical, err, source_root, Result};
use serde::Serialize;
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

#[derive(Serialize, Default)]
pub struct Check {
    pub path: Option<String>,
    pub message: String,
    pub candidates: Vec<String>,
}

fn sdk(p: &Path) -> bool {
    p.join("sdk_version").is_file() && p.join("cmake").is_dir()
}

fn resolve(key: &str, path: &Path) -> Result<(PathBuf, String)> {
    let path = canonical(path)?;
    match key {
        "workspace" => {
            if !path.join(".west/config").is_file() {
                return Err("找不到 .west/config".into());
            }
        }
        "source" => {
            if !source_root(&path) {
                return Err("找不到 VERSION 或 include/zephyr".into());
            }
            let version = fs::read_to_string(path.join("VERSION"))
                .map_err(err)?
                .lines()
                .take(3)
                .filter_map(|s| s.split_once('=').map(|(_, v)| v.trim().to_owned()))
                .collect::<Vec<_>>()
                .join(".");
            return Ok((path, format!("Zephyr {version}")));
        }
        "sdk" => {
            if !sdk(&path) {
                return Err("请选择含 sdk_version 和 cmake 的 SDK 版本目录".into());
            }
            let version = fs::read_to_string(path.join("sdk_version")).map_err(err)?;
            return Ok((path, format!("SDK {}", version.trim())));
        }
        "venv" => {
            let root = if path
                .file_name()
                .is_some_and(|n| n.eq_ignore_ascii_case("Scripts"))
            {
                path.parent().unwrap().to_owned()
            } else {
                path
            };
            if !root.join("pyvenv.cfg").is_file() || !root.join("Scripts/python.exe").is_file() {
                return Err("缺少 pyvenv.cfg 或 Scripts/python.exe".into());
            }
            return Ok((root, "虚拟环境结构有效".into()));
        }
        _ => {
            let exe = match key {
                "python" => "python.exe",
                "west" => "west.exe",
                "cmake" => "cmake.exe",
                "ninja" => "ninja.exe",
                "programmer" => "STM32_Programmer_CLI.exe",
                _ => return Err("未知工具".into()),
            };
            let found = if path.is_file() {
                path.file_name()
                    .is_some_and(|n| n.eq_ignore_ascii_case(exe))
                    .then_some(path)
            } else {
                ["", "bin", "Scripts"]
                    .iter()
                    .map(|sub| path.join(sub).join(exe))
                    .find(|p| p.is_file())
            };
            let file = found.ok_or_else(|| format!("指定位置找不到 {exe}"))?;
            return Ok((canonical(&file)?, "已找到可执行文件".into()));
        }
    }
    Ok((path, "目录结构有效".into()))
}

pub fn validate(input: BTreeMap<String, String>) -> BTreeMap<String, Check> {
    let mut out = BTreeMap::new();
    for (key, raw) in input {
        let path = Path::new(raw.trim());
        let mut item = Check::default();
        if raw.trim().is_empty() {
            item.message = "未配置".into();
        } else {
            match resolve(&key, path) {
                Ok((p, text)) => {
                    item.path = Some(p.display().to_string());
                    item.message = text;
                }
                Err(e) => {
                    item.message = e;
                    if key == "sdk" && path.is_absolute() {
                        if let Ok(children) = fs::read_dir(path) {
                            item.candidates = children
                                .flatten()
                                .map(|e| e.path())
                                .filter(|p| sdk(p))
                                .map(|p| p.display().to_string())
                                .take(50)
                                .collect();
                            item.candidates.sort();
                        }
                    }
                }
            }
        }
        out.insert(key, item);
    }
    if let Some(venv) = out.get("venv").and_then(|c| c.path.clone()) {
        for key in ["python", "west"] {
            if let Some(tool) = out.get_mut(key) {
                if tool
                    .path
                    .as_ref()
                    .is_some_and(|p| !Path::new(p).starts_with(&venv))
                {
                    tool.message = "已找到，位于所选虚拟环境之外".into();
                }
            }
        }
    }
    out
}
