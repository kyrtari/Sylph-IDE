//! Read-only environment discovery: suggests paths for the Zephyr environment form.
//!
//! Discovery never starts a process, never requires project trust and never writes
//! anything. Every suggestion is validated through `environment::validate` before it
//! is returned, so the form only receives statically valid paths.

use crate::{environment, workspace::canonical};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    ffi::OsStr,
    fs,
    path::{Path, PathBuf},
};

pub const KEYS: [&str; 11] = [
    "workspace",
    "source",
    "sdk",
    "venv",
    "python",
    "west",
    "cmake",
    "ninja",
    "programmer",
    "clangd",
    "gdb",
];

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Suggestion {
    pub value: String,
    pub source: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

#[derive(Serialize, Clone, Debug, Default)]
pub struct FieldDiscovery {
    pub suggestions: Vec<Suggestion>,
    pub notes: Vec<String>,
}

#[derive(Serialize, Clone, Debug, Default)]
pub struct Discovery {
    pub fields: BTreeMap<String, FieldDiscovery>,
    pub notes: Vec<String>,
}

#[derive(Deserialize, Clone, Debug)]
pub struct KnownProfile {
    pub name: String,
    pub input: BTreeMap<String, String>,
}

fn lookup_env<'a>(map: &'a BTreeMap<String, String>, key: &str) -> Option<&'a str> {
    map.iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(key))
        .map(|(_, value)| value.as_str())
}

fn env_value<'a>(map: &'a BTreeMap<String, String>, key: &str) -> Option<&'a str> {
    lookup_env(map, key).map(str::trim).filter(|v| !v.is_empty())
}

fn env_dir(map: &BTreeMap<String, String>, key: &str) -> Option<PathBuf> {
    env_value(map, key).map(PathBuf::from)
}

/// Expand `%NAME%` references in one pass. Unknown names stay untouched.
#[cfg_attr(not(windows), allow(dead_code))]
fn expand_env(value: &str, lookup: impl Fn(&str) -> Option<String>) -> String {
    let mut out = String::with_capacity(value.len());
    let mut rest = value;
    while let Some(start) = rest.find('%') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        match after.find('%') {
            Some(end) if end > 0 => {
                let name = &after[..end];
                match lookup(name) {
                    Some(found) => {
                        out.push_str(&found);
                        rest = &after[end + 1..];
                    }
                    None => {
                        out.push('%');
                        rest = after;
                    }
                }
            }
            _ => {
                out.push('%');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// Merge registry entries into the process environment. Keys already present in the
/// process environment (even empty) win, because child processes inherit that value.
#[cfg_attr(not(windows), allow(dead_code))]
fn merge_registry_entries(
    map: &mut BTreeMap<String, String>,
    entries: Vec<(String, String, bool)>,
) {
    for (name, value, expand) in entries {
        if name.eq_ignore_ascii_case("path") {
            continue;
        }
        if map.keys().any(|key| key.eq_ignore_ascii_case(&name)) {
            continue;
        }
        let value = if expand {
            expand_env(&value, |key| lookup_env(map, key).map(str::to_string))
        } else {
            value
        };
        if !value.trim().is_empty() {
            map.insert(name, value);
        }
    }
}

#[cfg(windows)]
fn registry_env() -> Vec<(String, String, bool)> {
    use winreg::{
        enums::{RegType, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ},
        types::FromRegValue,
        RegKey,
    };
    let sources = [
        (HKEY_CURRENT_USER, "Environment"),
        (
            HKEY_LOCAL_MACHINE,
            r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment",
        ),
    ];
    let mut entries = Vec::new();
    for (root, sub) in sources {
        let Ok(key) = RegKey::predef(root).open_subkey_with_flags(sub, KEY_READ) else {
            continue;
        };
        for (name, raw) in key.enum_values().flatten() {
            let Ok(value) = String::from_reg_value(&raw) else {
                continue;
            };
            entries.push((name, value, raw.vtype == RegType::REG_EXPAND_SZ));
        }
    }
    entries
}

/// Process environment, plus registry values for keys the process does not have.
pub fn system_env() -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    for (key, value) in std::env::vars_os() {
        if let (Some(key), Some(value)) = (key.to_str(), value.to_str()) {
            map.insert(key.to_string(), value.to_string());
        }
    }
    #[cfg(windows)]
    merge_registry_entries(&mut map, registry_env());
    map
}

fn resolve_value(key: &str, raw: &str) -> Option<String> {
    let value = raw.trim().trim_matches('"');
    if value.is_empty() {
        return None;
    }
    let checks = environment::validate(BTreeMap::from([(key.to_string(), value.to_string())]));
    checks.get(key).and_then(|check| check.path.clone())
}

fn push_suggestion(
    out: &mut Discovery,
    key: &str,
    value: String,
    source: &str,
    detail: Option<String>,
) {
    let field = out.fields.entry(key.to_string()).or_default();
    if field
        .suggestions
        .iter()
        .any(|existing| environment::same_path(&existing.value, &value))
    {
        return;
    }
    field.suggestions.push(Suggestion {
        value,
        source: source.to_string(),
        detail,
    });
}

fn add_resolved(
    out: &mut Discovery,
    key: &str,
    raw: &str,
    source: &str,
    detail: Option<String>,
) -> Option<String> {
    let value = resolve_value(key, raw)?;
    push_suggestion(out, key, value.clone(), source, detail);
    Some(value)
}

fn add_note(out: &mut Discovery, key: &str, text: impl Into<String>) {
    let text = text.into();
    let field = out.fields.entry(key.to_string()).or_default();
    if !field.notes.contains(&text) {
        field.notes.push(text);
    }
}

fn primary(out: &Discovery, key: &str) -> Option<String> {
    out.fields
        .get(key)
        .and_then(|field| field.suggestions.first())
        .map(|suggestion| suggestion.value.clone())
}

fn path_dirs(env: &BTreeMap<String, String>) -> Vec<PathBuf> {
    lookup_env(env, "PATH")
        .map(|value| {
            std::env::split_paths(OsStr::new(value))
                .filter(|dir| !dir.as_os_str().is_empty())
                .collect()
        })
        .unwrap_or_default()
}

/// Executable hits along PATH in order: `(1-based PATH position, canonical path)`.
fn path_hits(dirs: &[PathBuf], exe: &str) -> Vec<(usize, PathBuf)> {
    let mut hits: Vec<(usize, PathBuf)> = Vec::new();
    for (index, dir) in dirs.iter().enumerate() {
        let candidate = dir.join(exe);
        if !candidate.is_file() {
            continue;
        }
        let Ok(found) = canonical(&candidate) else {
            continue;
        };
        let text = found.display().to_string();
        if hits
            .iter()
            .any(|(_, existing)| environment::same_path(&existing.display().to_string(), &text))
        {
            continue;
        }
        hits.push((index + 1, found));
    }
    hits
}

fn add_path_tool(out: &mut Discovery, key: &str, dirs: &[PathBuf], exe: &str) {
    for (index, (position, hit)) in path_hits(dirs, exe).into_iter().enumerate() {
        let detail = (index > 0).then(|| format!("第 {position} 项"));
        add_resolved(out, key, &hit.display().to_string(), "PATH", detail);
    }
}

fn walk_up_workspace(start: &Path) -> Option<PathBuf> {
    let mut current = Some(start);
    for _ in 0..12 {
        let dir = current?;
        if dir.join(".west").join("config").is_file() {
            return canonical(dir).ok();
        }
        current = dir.parent();
    }
    None
}

fn version_key(path: &Path) -> Vec<u64> {
    let digits = |text: &str| -> Vec<u64> {
        text.split(|c: char| !c.is_ascii_digit())
            .filter(|part| !part.is_empty())
            .filter_map(|part| part.parse::<u64>().ok())
            .collect()
    };
    let version = fs::read_to_string(path.join("sdk_version")).unwrap_or_default();
    let parsed = digits(&version);
    if parsed.is_empty() {
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        digits(&name)
    } else {
        parsed
    }
}

/// SDK version directories directly under `dir`, newest first.
fn sdk_children(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut list: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_dir() && environment::sdk(path))
        .collect();
    list.sort_by(|a, b| {
        version_key(b)
            .cmp(&version_key(a))
            .then_with(|| a.cmp(b))
    });
    list
}

/// `zephyr-sdk-*` directories directly under `root`.
fn sdk_named_children(root: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(root) else {
        return Vec::new();
    };
    let mut list: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.is_dir()
                && environment::sdk(path)
                && path
                    .file_name()
                    .is_some_and(|name| name.to_string_lossy().to_lowercase().starts_with("zephyr-sdk-"))
        })
        .collect();
    list.sort_by(|a, b| {
        version_key(b)
            .cmp(&version_key(a))
            .then_with(|| a.cmp(b))
    });
    list
}

fn add_known(out: &mut Discovery, key: &str, known: &[KnownProfile]) {
    for profile in known {
        if let Some(raw) = profile.input.get(key) {
            add_resolved(out, key, raw, &format!("已有环境 · {}", profile.name), None);
        }
    }
}

fn tool_common_locations(
    env: &BTreeMap<String, String>,
    key: &str,
) -> Vec<(PathBuf, &'static str)> {
    let mut list: Vec<(PathBuf, &'static str)> = Vec::new();
    let program_files = env_dir(env, "ProgramFiles");
    let program_files_x86 = env_dir(env, "ProgramFiles(x86)");
    let local = env_dir(env, "LOCALAPPDATA");
    let profile = env_dir(env, "USERPROFILE");
    match key {
        "cmake" => {
            if let Some(dir) = &program_files {
                list.push((dir.join("CMake").join("bin").join("cmake.exe"), "常见安装位置"));
                for edition in ["Community", "Professional", "Enterprise", "BuildTools"] {
                    list.push((
                        dir.join("Microsoft Visual Studio")
                            .join("2022")
                            .join(edition)
                            .join("Common7")
                            .join("IDE")
                            .join("CommonExtensions")
                            .join("Microsoft")
                            .join("CMake")
                            .join("CMake")
                            .join("bin")
                            .join("cmake.exe"),
                        "Visual Studio 内置",
                    ));
                }
            }
            if let Some(dir) = &program_files_x86 {
                list.push((dir.join("CMake").join("bin").join("cmake.exe"), "常见安装位置"));
            }
            if let Some(dir) = &local {
                list.push((
                    dir.join("Programs")
                        .join("CMake")
                        .join("bin")
                        .join("cmake.exe"),
                    "常见安装位置",
                ));
            }
        }
        "ninja" => {
            if let Some(dir) = &program_files {
                list.push((dir.join("Ninja").join("ninja.exe"), "常见安装位置"));
            }
            if let Some(dir) = &local {
                list.push((
                    dir.join("Microsoft")
                        .join("WinGet")
                        .join("Links")
                        .join("ninja.exe"),
                    "WinGet",
                ));
                let packages = dir.join("Microsoft").join("WinGet").join("Packages");
                if let Ok(entries) = fs::read_dir(&packages) {
                    let mut found: Vec<PathBuf> = entries
                        .flatten()
                        .map(|entry| entry.path())
                        .filter(|path| {
                            path.file_name().is_some_and(|name| {
                                name.to_string_lossy()
                                    .to_lowercase()
                                    .starts_with("ninja-build.ninja_")
                            })
                        })
                        .map(|path| path.join("ninja.exe"))
                        .filter(|path| path.is_file())
                        .collect();
                    found.sort();
                    for path in found {
                        list.push((path, "WinGet"));
                    }
                }
            }
            if let Some(dir) = env_dir(env, "ProgramData") {
                list.push((
                    dir.join("chocolatey").join("bin").join("ninja.exe"),
                    "Chocolatey",
                ));
            }
            if let Some(dir) = &profile {
                list.push((dir.join("scoop").join("shims").join("ninja.exe"), "Scoop"));
            }
        }
        "clangd" => {
            if let Some(dir) = &program_files {
                list.push((dir.join("LLVM").join("bin").join("clangd.exe"), "常见安装位置"));
            }
            if let Some(dir) = &local {
                list.push((
                    dir.join("Programs")
                        .join("LLVM")
                        .join("bin")
                        .join("clangd.exe"),
                    "常见安装位置",
                ));
            }
        }
        "programmer" => {
            let tail = ["bin", "STM32_Programmer_CLI.exe"];
            let build = |root: PathBuf| {
                let mut path = root.join("STMicroelectronics").join("STM32CubeProgrammer");
                for part in tail {
                    path = path.join(part);
                }
                path
            };
            if let Some(dir) = &program_files {
                list.push((build(dir.clone()), "常见安装位置"));
            }
            if let Some(dir) = &program_files_x86 {
                list.push((build(dir.clone()), "常见安装位置"));
            }
            if let Some(dir) = &local {
                let mut path = dir
                    .join("Programs")
                    .join("STMicroelectronics")
                    .join("STM32CubeProgrammer");
                for part in tail {
                    path = path.join(part);
                }
                list.push((path, "常见安装位置"));
            }
            let mut path = PathBuf::from("C:\\ST").join("STM32CubeProgrammer");
            for part in tail {
                path = path.join(part);
            }
            list.push((path, "常见安装位置"));
        }
        _ => {}
    }
    list
}

fn exe_name(key: &str) -> &'static str {
    match key {
        "python" => "python.exe",
        "west" => "west.exe",
        "cmake" => "cmake.exe",
        "ninja" => "ninja.exe",
        "clangd" => "clangd.exe",
        "programmer" => "STM32_Programmer_CLI.exe",
        _ => "",
    }
}

pub fn discover(
    project: Option<&Path>,
    env: &BTreeMap<String, String>,
    known: &[KnownProfile],
) -> Discovery {
    let mut out = Discovery::default();
    for key in KEYS {
        out.fields.entry(key.to_string()).or_default();
    }

    let project = project.map(|path| canonical(path).unwrap_or_else(|_| path.to_path_buf()));
    let env_source = env_value(env, "ZEPHYR_BASE").and_then(|raw| resolve_value("source", raw));
    let project_ws = project.as_deref().and_then(walk_up_workspace);
    let env_ws = env_source
        .as_deref()
        .and_then(|path| walk_up_workspace(Path::new(path)));

    // west workspace
    if let Some(ws) = &project_ws {
        add_resolved(
            &mut out,
            "workspace",
            &ws.display().to_string(),
            "工程目录的 .west/config",
            None,
        );
    }
    if let Some(ws) = &env_ws {
        add_resolved(
            &mut out,
            "workspace",
            &ws.display().to_string(),
            "由 ZEPHYR_BASE 向上找到 .west/config",
            None,
        );
    }
    add_known(&mut out, "workspace", known);
    let primary_ws = primary(&out, "workspace");

    // Zephyr source
    if let Some(source) = &env_source {
        push_suggestion(
            &mut out,
            "source",
            source.clone(),
            "环境变量 ZEPHYR_BASE",
            None,
        );
    }
    let mut manifest_expected: Option<String> = None;
    if let Some(ws) = &project_ws {
        let expected = environment::manifest_source(ws);
        match add_resolved(
            &mut out,
            "source",
            &expected.display().to_string(),
            "工作区 .west/config 的 manifest",
            None,
        ) {
            Some(value) => manifest_expected = Some(value),
            None => add_note(
                &mut out,
                "source",
                format!(
                    "工作区 .west/config 指向的源码目录无效：{}",
                    expected.display()
                ),
            ),
        }
    }
    if let (Some(env_path), Some(manifest_path)) = (&env_source, &manifest_expected) {
        if !environment::same_path(env_path, manifest_path) {
            out.notes.push(format!(
                "ZEPHYR_BASE 指向 {env_path}，工作区 .west/config 指向 {manifest_path}，两者不一致，请确认要使用的源码目录"
            ));
        }
    }
    add_known(&mut out, "source", known);
    let primary_source = primary(&out, "source");
    let primary_ws_path = primary_ws.as_deref().map(PathBuf::from);
    let primary_source_path = primary_source.as_deref().map(PathBuf::from);

    // Zephyr SDK
    if let Some(raw) = env_value(env, "ZEPHYR_SDK_INSTALL_DIR") {
        if add_resolved(&mut out, "sdk", raw, "环境变量 ZEPHYR_SDK_INSTALL_DIR", None).is_none() {
            let children = sdk_children(Path::new(raw));
            if children.is_empty() {
                add_note(
                    &mut out,
                    "sdk",
                    "环境变量 ZEPHYR_SDK_INSTALL_DIR 指向的位置没有可用的 SDK 版本（缺少 sdk_version 或 cmake）",
                );
            } else {
                for (index, child) in children.iter().enumerate() {
                    let detail = (index == 0 && children.len() > 1).then(|| {
                        format!("父目录含 {} 个版本，优先最高版本", children.len())
                    });
                    add_resolved(
                        &mut out,
                        "sdk",
                        &child.display().to_string(),
                        "环境变量 ZEPHYR_SDK_INSTALL_DIR 下的版本",
                        detail,
                    );
                }
            }
        }
    }
    let mut sdk_roots: Vec<(PathBuf, &'static str, Option<String>)> = Vec::new();
    if let Some(ws) = &primary_ws_path {
        sdk_roots.push((ws.join("sdk"), "工作区 sdk 目录", None));
        if let Some(parent) = ws.parent() {
            sdk_roots.push((
                parent.to_path_buf(),
                "工作区上级目录",
                Some(parent.display().to_string()),
            ));
        }
    }
    if let Some(user) = env_dir(env, "USERPROFILE") {
        sdk_roots.push((user, "用户目录", None));
    }
    let mut drives: Vec<PathBuf> = Vec::new();
    for base in [
        primary_ws_path.as_deref(),
        primary_source_path.as_deref(),
        project.as_deref(),
    ]
    .into_iter()
    .flatten()
    {
        if let Some(root) = base.ancestors().last() {
            let text = root.display().to_string();
            if !drives
                .iter()
                .any(|drive| environment::same_path(&drive.display().to_string(), &text))
            {
                drives.push(root.to_path_buf());
            }
        }
    }
    for drive in drives {
        let detail = Some(drive.display().to_string());
        sdk_roots.push((drive, "盘根目录", detail));
    }
    for (root, source, detail) in &sdk_roots {
        for child in sdk_named_children(root) {
            add_resolved(
                &mut out,
                "sdk",
                &child.display().to_string(),
                source,
                detail.clone(),
            );
        }
    }
    add_known(&mut out, "sdk", known);
    let primary_sdk = primary(&out, "sdk");
    if out.fields["sdk"].suggestions.is_empty() {
        add_note(
            &mut out,
            "sdk",
            "未在环境变量或常见位置找到 Zephyr SDK，请手动选择版本目录",
        );
    }

    // Python virtual environment
    if let Some(raw) = env_value(env, "VIRTUAL_ENV") {
        if add_resolved(&mut out, "venv", raw, "环境变量 VIRTUAL_ENV", None).is_none() {
            add_note(
                &mut out,
                "venv",
                "环境变量 VIRTUAL_ENV 指向的位置不是有效的虚拟环境",
            );
        }
    }
    let venv_bases: Vec<(PathBuf, &'static str)> = match (&primary_ws_path, &primary_source_path) {
        (Some(ws), _) => vec![
            (ws.join(".venv"), "工作区 .venv"),
            (ws.join("venv"), "工作区 venv"),
            (ws.join(".zephyr-venv"), "工作区 .zephyr-venv"),
        ],
        (None, Some(source)) => source
            .parent()
            .map(|parent| vec![(parent.join(".venv"), "源码上级 .venv")])
            .unwrap_or_default(),
        _ => Vec::new(),
    };
    for (dir, source) in &venv_bases {
        add_resolved(&mut out, "venv", &dir.display().to_string(), source, None);
    }
    add_known(&mut out, "venv", known);
    let venv = primary(&out, "venv");
    if let Some(venv_path) = &venv {
        let scripts = Path::new(venv_path).join("Scripts");
        let detail = Some(venv_path.clone());
        let python = scripts.join("python.exe");
        if add_resolved(
            &mut out,
            "python",
            &python.display().to_string(),
            "由虚拟环境推导",
            detail.clone(),
        )
        .is_none()
        {
            add_note(
                &mut out,
                "python",
                "虚拟环境中没有 Scripts/python.exe，请手动填写",
            );
        }
        let west = scripts.join("west.exe");
        if add_resolved(
            &mut out,
            "west",
            &west.display().to_string(),
            "由虚拟环境推导",
            detail,
        )
        .is_none()
        {
            add_note(
                &mut out,
                "west",
                "虚拟环境中没有 Scripts/west.exe，请手动填写或先在该环境安装 west",
            );
        }
    } else {
        add_note(
            &mut out,
            "venv",
            "未找到虚拟环境，请手动填写（例如工作区下的 .venv）",
        );
        add_note(
            &mut out,
            "python",
            "未找到虚拟环境，Python 需手动填写（不会从 PATH 自动取系统 Python）",
        );
        add_note(
            &mut out,
            "west",
            "未找到虚拟环境，west 需手动填写（不会从 PATH 自动取系统 west）",
        );
        out.notes.push(
            "未找到虚拟环境：Python 与 west 不会从 PATH 自动填写，请手动指定虚拟环境或工具路径"
                .into(),
        );
    }
    let dirs = path_dirs(env);
    for (exe, label) in [("python.exe", "Python"), ("west.exe", "west")] {
        if let Some((_, hit)) = path_hits(&dirs, exe).into_iter().next() {
            out.notes.push(format!(
                "已忽略 PATH 中的 {exe}（{}）：{label} 必须来自虚拟环境",
                hit.display()
            ));
        }
    }

    // PATH tools
    for key in ["cmake", "ninja", "clangd"] {
        add_path_tool(&mut out, key, &dirs, exe_name(key));
    }
    if let Some(raw) = env_value(env, "STM32_PRG_PATH") {
        if add_resolved(&mut out, "programmer", raw, "环境变量 STM32_PRG_PATH", None).is_none() {
            add_note(
                &mut out,
                "programmer",
                "环境变量 STM32_PRG_PATH 指向的位置没有 STM32_Programmer_CLI.exe",
            );
        }
    }
    add_path_tool(&mut out, "programmer", &dirs, exe_name("programmer"));

    // Common install locations
    for key in ["cmake", "ninja", "clangd", "programmer"] {
        for (path, source) in tool_common_locations(env, key) {
            add_resolved(&mut out, key, &path.display().to_string(), source, None);
        }
    }
    for key in ["cmake", "ninja", "clangd", "programmer"] {
        add_known(&mut out, key, known);
    }
    for (key, label) in [("cmake", "CMake"), ("ninja", "Ninja")] {
        if out.fields[key].suggestions.is_empty() {
            add_note(
                &mut out,
                key,
                format!("未在环境变量或常见位置找到 {label}，请手动填写"),
            );
        }
    }
    if out.fields["programmer"].suggestions.is_empty() {
        add_note(
            &mut out,
            "programmer",
            "未在环境变量或常见位置找到 STM32CubeProgrammer，请手动填写（仅烧录需要）",
        );
    }

    // GDB: cross debugger from the selected SDK, then PATH, then known profiles.
    if let Some(sdk_path) = &primary_sdk {
        let gnu = Path::new(sdk_path).join("gnu");
        let mut arches: Vec<(String, PathBuf)> = Vec::new();
        if let Ok(entries) = fs::read_dir(&gnu) {
            for entry in entries.flatten() {
                let dir = entry.path();
                let Some(arch) = dir.file_name().and_then(|name| name.to_str()).map(str::to_string)
                else {
                    continue;
                };
                let bin = dir.join("bin");
                let plain = bin.join(format!("{arch}-gdb.exe"));
                if plain.is_file() {
                    arches.push((arch, plain));
                    continue;
                }
                let with_python = bin.join(format!("{arch}-gdb-py.exe"));
                if with_python.is_file() {
                    arches.push((arch, with_python));
                }
            }
        }
        // Offer the ARM debugger first and only a few common alternatives: an SDK
        // ships dozens of architectures and listing them all buries the form.
        let mut ordered: Vec<(String, PathBuf)> = Vec::new();
        for preferred in [
            "arm-zephyr-eabi",
            "riscv64-zephyr-elf",
            "xtensa-espressif_esp32_zephyr-elf",
            "x86_64-zephyr-elf",
        ] {
            if let Some(found) = arches.iter().find(|(arch, _)| arch == preferred) {
                ordered.push(found.clone());
            }
        }
        if ordered.is_empty() {
            arches.sort_by(|a, b| a.0.cmp(&b.0));
            ordered.extend(arches.iter().take(3).cloned());
        }
        for (arch, file) in &ordered {
            add_resolved(
                &mut out,
                "gdb",
                &file.display().to_string(),
                "由 Zephyr SDK 推导",
                Some(arch.clone()),
            );
        }
        if arches.is_empty() {
            add_note(
                &mut out,
                "gdb",
                "所选 Zephyr SDK 中未找到 gnu 交叉 GDB，可手动填写或留空",
            );
        }
    }
    for exe in ["arm-zephyr-eabi-gdb.exe", "arm-none-eabi-gdb.exe"] {
        add_path_tool(&mut out, "gdb", &dirs, exe);
    }
    add_known(&mut out, "gdb", known);
    if out.fields["gdb"].suggestions.is_empty() {
        if let Some((_, hit)) = path_hits(&dirs, "gdb.exe").into_iter().next() {
            add_note(
                &mut out,
                "gdb",
                format!(
                    "PATH 中的 gdb.exe（{}）可能是主机 GDB，未自动采用，请手动确认",
                    hit.display()
                ),
            );
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn touch(path: &Path) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, []).unwrap();
    }

    fn text(path: &Path, content: &str) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, content).unwrap();
    }

    fn display(path: &Path) -> String {
        canonical(path).unwrap().display().to_string()
    }

    struct Fixture {
        _temp: tempfile::TempDir,
        root: PathBuf,
    }

    impl Fixture {
        fn new() -> Self {
            let temp = tempfile::tempdir().unwrap();
            let root = temp.path().to_path_buf();
            Self { _temp: temp, root }
        }
        fn path(&self) -> PathBuf {
            self.root.clone()
        }
        fn ws(&self) -> PathBuf {
            self.root.join("Zephyr")
        }
        fn sdk(&self) -> PathBuf {
            self.ws().join("sdk").join("zephyr-sdk-1.0.1")
        }
        fn venv(&self) -> PathBuf {
            self.ws().join(".venv")
        }
        fn tools(&self) -> PathBuf {
            self.root.join("tools")
        }
        fn cube(&self) -> PathBuf {
            self.root.join("cube")
        }
        fn build(&self) -> PathBuf {
            text(
                &self.ws().join(".west").join("config"),
                "[manifest]\npath = zephyr\n",
            );
            text(&self.ws().join("zephyr").join("VERSION"), "VERSION_MAJOR = 4\n");
            fs::create_dir_all(self.ws().join("zephyr").join("include").join("zephyr")).unwrap();
            text(&self.sdk().join("sdk_version"), "1.0.1\n");
            fs::create_dir_all(self.sdk().join("cmake")).unwrap();
            touch(&self.sdk().join("gnu").join("arm-zephyr-eabi").join("bin").join("arm-zephyr-eabi-gdb.exe"));
            touch(&self.sdk().join("gnu").join("riscv64-zephyr-elf").join("bin").join("riscv64-zephyr-elf-gdb.exe"));
            text(&self.venv().join("pyvenv.cfg"), "home = C:/Python\n");
            touch(&self.venv().join("Scripts").join("python.exe"));
            touch(&self.venv().join("Scripts").join("west.exe"));
            touch(&self.tools().join("cmake.exe"));
            touch(&self.tools().join("ninja.exe"));
            touch(&self.tools().join("clangd.exe"));
            touch(&self.cube().join("STM32_Programmer_CLI.exe"));
            self.path()
        }
    }

    fn value(discovery: &Discovery, key: &str) -> Option<String> {
        discovery
            .fields
            .get(key)
            .and_then(|field| field.suggestions.first())
            .map(|suggestion| suggestion.value.clone())
    }

    #[test]
    fn discovers_all_fields_from_workspace_env_and_path() {
        let fixture = Fixture::new();
        let root = fixture.build();
        let project = fixture.ws().join("app");
        fs::create_dir_all(&project).unwrap();
        let env = BTreeMap::from([
            ("ZEPHYR_BASE".to_string(), fixture.ws().join("zephyr").display().to_string()),
            ("STM32_PRG_PATH".to_string(), fixture.cube().display().to_string()),
            ("PATH".to_string(), fixture.tools().display().to_string()),
            ("USERPROFILE".to_string(), root.join("home").display().to_string()),
        ]);
        let discovery = discover(Some(&project), &env, &[]);
        assert_eq!(value(&discovery, "workspace"), Some(display(&fixture.ws())));
        assert_eq!(
            value(&discovery, "source"),
            Some(display(&fixture.ws().join("zephyr")))
        );
        assert_eq!(value(&discovery, "sdk"), Some(display(&fixture.sdk())));
        assert_eq!(value(&discovery, "venv"), Some(display(&fixture.venv())));
        assert_eq!(
            value(&discovery, "python"),
            Some(display(&fixture.venv().join("Scripts").join("python.exe")))
        );
        assert_eq!(
            value(&discovery, "west"),
            Some(display(&fixture.venv().join("Scripts").join("west.exe")))
        );
        assert_eq!(
            value(&discovery, "cmake"),
            Some(display(&fixture.tools().join("cmake.exe")))
        );
        assert_eq!(
            value(&discovery, "ninja"),
            Some(display(&fixture.tools().join("ninja.exe")))
        );
        assert_eq!(
            value(&discovery, "clangd"),
            Some(display(&fixture.tools().join("clangd.exe")))
        );
        assert_eq!(
            value(&discovery, "programmer"),
            Some(display(&fixture.cube().join("STM32_Programmer_CLI.exe")))
        );
        let gdb = discovery.fields["gdb"].suggestions.clone();
        assert_eq!(
            gdb[0].value,
            display(&fixture.sdk().join("gnu").join("arm-zephyr-eabi").join("bin").join("arm-zephyr-eabi-gdb.exe"))
        );
        assert_eq!(gdb[0].detail.as_deref(), Some("arm-zephyr-eabi"));
        assert_eq!(gdb[1].detail.as_deref(), Some("riscv64-zephyr-elf"));
        assert!(gdb[0].source.contains("SDK"));
        let workspace = &discovery.fields["workspace"].suggestions[0];
        assert!(workspace.source.contains(".west"));
        let python = &discovery.fields["python"].suggestions[0];
        assert_eq!(python.source, "由虚拟环境推导");
        let cmake = &discovery.fields["cmake"].suggestions[0];
        assert_eq!(cmake.source, "PATH");
        let programmer = &discovery.fields["programmer"].suggestions[0];
        assert_eq!(programmer.source, "环境变量 STM32_PRG_PATH");
        assert!(discovery.fields["clangd"].notes.is_empty());
    }

    #[test]
    fn never_fills_python_or_west_from_path_without_venv() {
        let fixture = Fixture::new();
        let root = fixture.build();
        fs::remove_dir_all(fixture.venv()).unwrap();
        fs::remove_dir_all(fixture.ws().join("sdk")).unwrap();
        let path = root.join("python312");
        touch(&path.join("python.exe"));
        touch(&path.join("west.exe"));
        let env = BTreeMap::from([
            ("ZEPHYR_BASE".to_string(), fixture.ws().join("zephyr").display().to_string()),
            ("PATH".to_string(), format!("{};{}", path.display(), fixture.tools().display())),
        ]);
        let discovery = discover(None, &env, &[]);
        assert!(discovery.fields["venv"].suggestions.is_empty());
        assert!(discovery.fields["python"].suggestions.is_empty());
        assert!(discovery.fields["west"].suggestions.is_empty());
        assert!(discovery.fields["python"].notes.iter().any(|note| note.contains("虚拟环境")));
        assert!(discovery.fields["west"].notes.iter().any(|note| note.contains("虚拟环境")));
        assert!(discovery.notes.iter().any(|note| note.contains("python.exe") && note.contains("已忽略")));
        assert!(discovery.notes.iter().any(|note| note.contains("west.exe") && note.contains("已忽略")));
    }

    #[test]
    fn venv_without_west_leaves_west_empty() {
        let fixture = Fixture::new();
        let root = fixture.build();
        fs::remove_file(fixture.venv().join("Scripts").join("west.exe")).unwrap();
        let env = BTreeMap::from([
            ("VIRTUAL_ENV".to_string(), fixture.venv().display().to_string()),
            ("PATH".to_string(), fixture.tools().display().to_string()),
        ]);
        let discovery = discover(None, &env, &[]);
        assert_eq!(value(&discovery, "venv"), Some(display(&fixture.venv())));
        assert_eq!(
            value(&discovery, "python"),
            Some(display(&fixture.venv().join("Scripts").join("python.exe")))
        );
        assert!(discovery.fields["west"].suggestions.is_empty());
        assert!(discovery.fields["west"].notes.iter().any(|note| note.contains("west.exe")));
        assert!(root.exists());
    }

    #[test]
    fn sdk_parent_enumerates_versions_newest_first() {
        let fixture = Fixture::new();
        let root = fixture.build();
        let parent = root.join("sdks");
        for version in ["0.16.8", "1.0.1"] {
            let dir = parent.join(format!("zephyr-sdk-{version}"));
            text(&dir.join("sdk_version"), &format!("{version}\n"));
            fs::create_dir_all(dir.join("cmake")).unwrap();
        }
        let env = BTreeMap::from([(
            "ZEPHYR_SDK_INSTALL_DIR".to_string(),
            parent.display().to_string(),
        )]);
        let discovery = discover(None, &env, &[]);
        let suggestions = &discovery.fields["sdk"].suggestions;
        assert_eq!(suggestions.len(), 2);
        assert!(suggestions[0].value.ends_with("zephyr-sdk-1.0.1"));
        assert!(suggestions[1].value.ends_with("zephyr-sdk-0.16.8"));
        assert!(suggestions[0].detail.as_deref().unwrap().contains("2 个版本"));
        assert_eq!(suggestions[0].source, "环境变量 ZEPHYR_SDK_INSTALL_DIR 下的版本");
    }

    #[test]
    fn conflicting_source_and_manifest_are_both_reported() {
        let fixture = Fixture::new();
        let root = fixture.build();
        let other = root.join("other_zephyr");
        text(&other.join("VERSION"), "VERSION_MAJOR = 3\n");
        fs::create_dir_all(other.join("include").join("zephyr")).unwrap();
        let project = fixture.ws().join("app");
        fs::create_dir_all(&project).unwrap();
        let env = BTreeMap::from([(
            "ZEPHYR_BASE".to_string(),
            other.display().to_string(),
        )]);
        let discovery = discover(Some(&project), &env, &[]);
        let sources: Vec<&str> = discovery.fields["source"]
            .suggestions
            .iter()
            .map(|suggestion| suggestion.value.as_str())
            .collect();
        assert_eq!(sources.len(), 2, "{sources:?}");
        assert_eq!(sources[0], display(&other));
        assert_eq!(sources[1], display(&fixture.ws().join("zephyr")));
        assert!(discovery.notes.iter().any(|note| note.contains("不一致")));
        assert_eq!(
            discovery.fields["source"].suggestions[0].source,
            "环境变量 ZEPHYR_BASE"
        );
        assert_eq!(
            discovery.fields["source"].suggestions[1].source,
            "工作区 .west/config 的 manifest"
        );
    }

    #[test]
    fn known_profiles_are_lowest_priority_alternatives() {
        let fixture = Fixture::new();
        let root = fixture.build();
        let extra = root.join("cmake_extra").join("cmake.exe");
        touch(&extra);
        let known = vec![KnownProfile {
            name: "旧环境".into(),
            input: BTreeMap::from([
                ("cmake".to_string(), extra.display().to_string()),
                ("gdb".to_string(), String::new()),
            ]),
        }];
        let env = BTreeMap::from([(
            "PATH".to_string(),
            fixture.tools().display().to_string(),
        )]);
        let discovery = discover(None, &env, &known);
        let cmake = &discovery.fields["cmake"].suggestions;
        assert_eq!(cmake[0].source, "PATH");
        let fallback = cmake
            .iter()
            .find(|suggestion| suggestion.value == display(&extra))
            .expect("known profile value listed");
        assert_eq!(fallback.source, "已有环境 · 旧环境");
    }

    #[test]
    fn path_lists_every_hit_with_position_detail() {
        let fixture = Fixture::new();
        let root = fixture.build();
        let second = root.join("second").join("bin");
        touch(&second.join("ninja.exe"));
        let env = BTreeMap::from([(
            "PATH".to_string(),
            format!("{};{}", fixture.tools().display(), second.display()),
        )]);
        let discovery = discover(None, &env, &[]);
        let ninja = &discovery.fields["ninja"].suggestions;
        assert_eq!(ninja.len(), 2);
        assert_eq!(ninja[0].value, display(&fixture.tools().join("ninja.exe")));
        assert_eq!(ninja[0].detail, None);
        assert_eq!(ninja[1].value, display(&second.join("ninja.exe")));
        assert_eq!(ninja[1].detail.as_deref(), Some("第 2 项"));
    }

    #[test]
    fn stale_path_entries_are_skipped() {
        let fixture = Fixture::new();
        let root = fixture.build();
        let env = BTreeMap::from([(
            "PATH".to_string(),
            format!("{};{}", root.join("missing").display(), fixture.tools().display()),
        )]);
        let discovery = discover(None, &env, &[]);
        let cmake = &discovery.fields["cmake"].suggestions;
        assert_eq!(cmake[0].value, display(&fixture.tools().join("cmake.exe")));
        assert_eq!(cmake[0].detail, None);
    }

    #[test]
    fn expand_env_replaces_known_names_only() {
        let map = BTreeMap::from([
            ("USERPROFILE".to_string(), "D:\\Users\\dev".to_string()),
            ("LOCALAPPDATA".to_string(), "D:\\Users\\dev\\AppData\\Local".to_string()),
        ]);
        let lookup = |name: &str| lookup_env(&map, name).map(str::to_string);
        assert_eq!(
            expand_env("%USERPROFILE%\\sdk", &lookup),
            "D:\\Users\\dev\\sdk"
        );
        assert_eq!(
            expand_env("%userprofile%\\%LOCALAPPDATA%", &lookup),
            "D:\\Users\\dev\\D:\\Users\\dev\\AppData\\Local"
        );
        assert_eq!(expand_env("%UNKNOWN%\\x", &lookup), "%UNKNOWN%\\x");
        assert_eq!(expand_env("100% done", &lookup), "100% done");
    }

    #[test]
    fn registry_entries_only_fill_missing_keys_and_skip_path() {
        let mut map = BTreeMap::from([
            ("ZEPHYR_BASE".to_string(), String::new()),
            ("USERPROFILE".to_string(), "D:\\Users\\dev".to_string()),
        ]);
        merge_registry_entries(
            &mut map,
            vec![
                ("ZEPHYR_BASE".to_string(), "D:\\other".to_string(), false),
                ("PATH".to_string(), "C:\\stale".to_string(), false),
                ("ZEPHYR_SDK_INSTALL_DIR".to_string(), "%USERPROFILE%\\sdk".to_string(), true),
                ("STM32_PRG_PATH".to_string(), "D:\\cube".to_string(), false),
                ("EMPTY".to_string(), "  ".to_string(), false),
            ],
        );
        assert_eq!(lookup_env(&map, "ZEPHYR_BASE"), Some(""));
        assert_eq!(lookup_env(&map, "PATH"), None);
        assert_eq!(
            lookup_env(&map, "ZEPHYR_SDK_INSTALL_DIR"),
            Some("D:\\Users\\dev\\sdk")
        );
        assert_eq!(lookup_env(&map, "STM32_PRG_PATH"), Some("D:\\cube"));
        assert_eq!(lookup_env(&map, "EMPTY"), None);
    }

    #[test]
    fn gdb_does_not_take_bare_gdb_from_path() {
        let fixture = Fixture::new();
        let root = fixture.build();
        let host = root.join("host");
        touch(&host.join("gdb.exe"));
        let env = BTreeMap::from([("PATH".to_string(), host.display().to_string())]);
        let discovery = discover(None, &env, &[]);
        assert!(discovery.fields["gdb"].suggestions.is_empty());
        assert!(discovery.fields["gdb"].notes.iter().any(|note| note.contains("主机 GDB")));
    }
}

