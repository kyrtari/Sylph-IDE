use crate::{
    job::run_capture,
    workspace::{canonical, err, source_root, Result},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashMap},
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        RwLock,
    },
    time::{Duration, SystemTime, UNIX_EPOCH},
};

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Check {
    pub path: Option<String>,
    pub message: String,
    pub candidates: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conflict: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ToolInfo {
    pub path: String,
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub conflict: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct WorkspaceInfo {
    pub configured: Option<String>,
    pub topdir: Option<String>,
    pub expected_source: Option<String>,
    pub source: Option<String>,
    pub ok: bool,
    pub message: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct WestInfo {
    pub present: bool,
    pub version: Option<String>,
    pub build_ok: bool,
    pub flash_ok: bool,
    pub message: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct EnvSnapshot {
    pub id: String,
    pub created_at: u64,
    pub inputs: BTreeMap<String, String>,
    pub tools: BTreeMap<String, ToolInfo>,
    pub paths: BTreeMap<String, String>,
    pub env: BTreeMap<String, String>,
    pub path_prefix: Vec<String>,
    pub conflicts: BTreeMap<String, String>,
    pub workspace: WorkspaceInfo,
    pub west: WestInfo,
    pub boards: Vec<String>,
    pub build_ok: bool,
    pub build_message: String,
    pub flash_ok: bool,
    pub flash_message: String,
    pub checks: BTreeMap<String, Check>,
}

#[derive(Default)]
pub struct Snapshots {
    items: RwLock<HashMap<String, EnvSnapshot>>,
    seq: AtomicU64,
}

impl Snapshots {
    pub fn store(&self, mut snapshot: EnvSnapshot) -> EnvSnapshot {
        let sequence = self.seq.fetch_add(1, Ordering::SeqCst) + 1;
        snapshot.id = format!("env-{sequence}");
        if let Ok(mut items) = self.items.write() {
            items.insert(snapshot.id.clone(), snapshot.clone());
            while items.len() > 50 {
                let oldest = items
                    .keys()
                    .filter_map(|key| {
                        key.strip_prefix("env-")
                            .and_then(|n| n.parse::<u64>().ok())
                            .map(|n| (n, key.clone()))
                    })
                    .min_by_key(|(n, _)| *n)
                    .map(|(_, key)| key);
                match oldest {
                    Some(key) => {
                        items.remove(&key);
                    }
                    None => break,
                }
            }
        }
        snapshot
    }

    pub fn get(&self, id: &str) -> Option<EnvSnapshot> {
        self.items.read().ok()?.get(id).cloned()
    }
}

pub(crate) fn sdk(p: &Path) -> bool {
    p.join("sdk_version").is_file() && p.join("cmake").is_dir()
}

#[test]
fn only_blank_fields_inherit_venv_tools() {
    let temp = tempfile::tempdir().unwrap();
    let scripts = temp.path().join("Scripts");
    fs::create_dir(&scripts).unwrap();
    for path in ["pyvenv.cfg", "Scripts/python.exe", "Scripts/west.exe"] {
        fs::write(temp.path().join(path), []).unwrap();
    }
    let mut inputs = BTreeMap::from([("venv".to_string(), temp.path().display().to_string())]);
    let fallback = resolved_map(&validate(inputs.clone()), &inputs);
    for tool in ["python", "west"] {
        assert!(fallback.contains_key(tool));
        inputs.insert(
            tool.into(),
            temp.path().join("missing").display().to_string(),
        );
        assert!(!resolved_map(&validate(inputs.clone()), &inputs).contains_key(tool));
    }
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
        "gdb" => {
            let found = if path.is_file() {
                path.file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| {
                        let name = name.to_ascii_lowercase();
                        name == "gdb.exe"
                            || name.ends_with("-gdb.exe")
                            || name.ends_with("-gdb-py.exe")
                    })
                    .then_some(path)
            } else {
                [
                    "arm-zephyr-eabi-gdb.exe",
                    "arm-none-eabi-gdb.exe",
                    "gdb.exe",
                ]
                .iter()
                .flat_map(|name| [path.join(name), path.join("bin").join(name)])
                .find(|file| file.is_file())
            };
            let file = found.ok_or("请选择 GDB 可执行文件或其工具链目录")?;
            return Ok((canonical(&file)?, "已找到调试器".into()));
        }
        _ => {
            let exe = match key {
                "python" => "python.exe",
                "west" => "west.exe",
                "cmake" => "cmake.exe",
                "ninja" => "ninja.exe",
                "clangd" => "clangd.exe",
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

#[test]
fn gdb_selection_is_optional_and_never_falls_back_to_path() {
    let root = tempfile::tempdir().unwrap();
    let bin = root.path().join("bin");
    fs::create_dir(&bin).unwrap();
    let gdb = bin.join("arm-zephyr-eabi-gdb.exe");
    fs::write(&gdb, b"").unwrap();
    let other = bin.join("riscv64-zephyr-elf-gdb.exe");
    fs::write(&other, b"").unwrap();
    assert_eq!(
        resolve("gdb", root.path()).unwrap().0,
        canonical(&gdb).unwrap()
    );
    assert_eq!(
        resolve("gdb", &other).unwrap().0,
        canonical(&other).unwrap()
    );
    assert!(resolve("gdb", &bin.join("missing-gdb.exe")).is_err());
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

fn resolved_map(
    checks: &BTreeMap<String, Check>,
    inputs: &BTreeMap<String, String>,
) -> BTreeMap<String, PathBuf> {
    let mut paths: BTreeMap<_, _> = checks
        .iter()
        .filter_map(|(k, c)| Some((k.clone(), PathBuf::from(c.path.as_ref()?))))
        .collect();
    if let Some(venv) = paths.get("venv").cloned() {
        for key in ["python", "west"] {
            if inputs.get(key).is_some_and(|s| !s.trim().is_empty()) {
                continue;
            }
            let candidate = venv.join("Scripts").join(format!("{key}.exe"));
            if candidate.is_file() {
                if let Ok(path) = canonical(&candidate) {
                    paths.insert(key.into(), path);
                }
            }
        }
    }
    paths
}

// Opening an editor or inspecting an existing build must not run west or probe tools.
pub fn inspection(input: BTreeMap<String, String>) -> EnvSnapshot {
    let checks = validate(input.clone());
    let mut snapshot = EnvSnapshot::default();
    for (key, path) in resolved_map(&checks, &input) {
        let path = path.display().to_string();
        if matches!(key.as_str(), "workspace" | "source" | "sdk" | "venv") {
            snapshot.paths.insert(key, path);
        } else {
            snapshot.tools.insert(
                key,
                ToolInfo {
                    path,
                    version: None,
                    conflict: None,
                },
            );
        }
    }
    snapshot.workspace.topdir = snapshot.paths.get("workspace").cloned();
    snapshot.inputs = input;
    snapshot.path_prefix = child_dirs(&snapshot.tools, &snapshot.paths);
    snapshot.checks = checks;
    snapshot
}

// Direct launches use absolute paths. Detect shadowing of tools west/CMake resolve by name.
pub fn check_tools(snapshot: &EnvSnapshot) -> Result<()> {
    let resolved = resolved_map(&validate(snapshot.inputs.clone()), &snapshot.inputs);
    for (key, expected) in snapshot
        .paths
        .iter()
        .chain(snapshot.tools.iter().map(|(k, v)| (k, &v.path)))
    {
        if key == "programmer" {
            continue;
        }
        if !resolved
            .get(key)
            .is_some_and(|actual| same_path(&actual.to_string_lossy(), expected))
        {
            return Err(format!(
                "手选路径已失效或改变：{key} · {expected}，请重新探测环境"
            ));
        }
    }
    for key in ["python", "cmake", "ninja"] {
        let wanted = exe(snapshot, key)?;
        if let Some(first) = snapshot
            .path_prefix
            .iter()
            .map(|dir| Path::new(dir).join(format!("{key}.exe")))
            .find(|p| p.is_file())
        {
            if !same_path(wanted, &first.to_string_lossy()) {
                return Err(format!(
                    "工具目录冲突：{key} 实际为 {}，手选为 {wanted}，请调整环境",
                    first.display()
                ));
            }
        }
    }
    Ok(())
}

pub fn programmer_current(snapshot: &EnvSnapshot) -> bool {
    let Some(selected) = snapshot.tools.get("programmer") else {
        return false;
    };
    snapshot.inputs.get("programmer").is_some_and(|input| {
        resolve("programmer", Path::new(input))
            .is_ok_and(|(path, _)| same_path(&selected.path, &path.to_string_lossy()))
    })
}

fn child_dirs(tools: &BTreeMap<String, ToolInfo>, paths: &BTreeMap<String, String>) -> Vec<String> {
    let mut dirs: Vec<String> = Vec::new();
    let mut push = |dir: String| {
        if !dir.is_empty() && !dirs.iter().any(|d| d.eq_ignore_ascii_case(&dir)) {
            dirs.push(dir);
        }
    };
    for key in ["python", "ninja", "cmake", "west"] {
        if let Some(tool) = tools.get(key) {
            if let Some(parent) = Path::new(&tool.path).parent() {
                push(parent.display().to_string());
            }
        }
    }
    if let Some(venv) = paths.get("venv") {
        push(Path::new(venv).join("Scripts").display().to_string());
    }
    if let Some(parent) = tools
        .get("programmer")
        .and_then(|t| Path::new(&t.path).parent())
    {
        push(parent.display().to_string());
    }
    dirs
}

fn apply_child_env(cmd: &mut Command, env_map: &BTreeMap<String, String>, dirs: &[String]) {
    for key in ["VIRTUAL_ENV", "ZEPHYR_BASE", "ZEPHYR_SDK_INSTALL_DIR"] {
        match env_map.get(key) {
            Some(value) => {
                cmd.env(key, value);
            }
            None => {
                cmd.env_remove(key);
            }
        }
    }
    let mut path_dirs: Vec<String> = dirs.to_vec();
    if let Some(existing) = std::env::var_os("PATH") {
        for part in std::env::split_paths(&existing) {
            let text = part.to_string_lossy().into_owned();
            if !text.is_empty() && !path_dirs.iter().any(|d| d.eq_ignore_ascii_case(&text)) {
                path_dirs.push(text);
            }
        }
    }
    let joined = std::env::join_paths(path_dirs.iter().map(Path::new)).unwrap_or_default();
    cmd.env("PATH", joined);
}

fn prepared(
    exe: &str,
    args: &[&str],
    cwd: Option<&Path>,
    env_map: &BTreeMap<String, String>,
    dirs: &[String],
) -> Command {
    let mut cmd = Command::new(exe);
    cmd.args(args);
    if let Some(dir) = cwd {
        cmd.current_dir(dir);
    }
    apply_child_env(&mut cmd, env_map, dirs);
    cmd
}

pub fn build_command(snapshot: &EnvSnapshot, exe: &str, args: &[&str], cwd: &Path) -> Command {
    prepared(exe, args, Some(cwd), &snapshot.env, &snapshot.path_prefix)
}

pub fn exe<'a>(snapshot: &'a EnvSnapshot, key: &str) -> Result<&'a str> {
    snapshot
        .tools
        .get(key)
        .map(|tool| tool.path.as_str())
        .ok_or_else(|| format!("环境快照缺少 {key}"))
}

fn first_line(text: &str) -> Option<String> {
    text.lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(|line| line.chars().take(160).collect())
}

fn probe_version(
    cancel: &AtomicBool,
    exe: &str,
    is_programmer: bool,
    env_map: &BTreeMap<String, String>,
    dirs: &[String],
) -> Result<Option<String>> {
    let timeout = Duration::from_secs(8);
    let mut output = run_capture(
        prepared(exe, &["--version"], None, env_map, dirs),
        timeout,
        cancel,
    )
    .map_err(err)?;
    if is_programmer
        && (output.code != Some(0)
            || (output.stdout.trim().is_empty() && output.stderr.trim().is_empty()))
    {
        output = run_capture(prepared(exe, &["-v"], None, env_map, dirs), timeout, cancel)
            .map_err(err)?;
    }
    if output.timed_out {
        return Err("版本探测超时".into());
    }
    // CubeProgrammer prints an ASCII rule before its product/version banner.
    let version = output
        .stdout
        .lines()
        .chain(output.stderr.lines())
        .map(str::trim)
        .find(|line| line.chars().any(char::is_alphanumeric))
        .map(|line| line.chars().take(160).collect::<String>());
    if output.code != Some(0) || version.is_none() {
        return Err(format!(
            "版本命令失败（{:?}） {}",
            output.code,
            version.unwrap_or_default()
        ));
    }
    Ok(version)
}

pub(crate) fn manifest_source(workspace: &Path) -> PathBuf {
    let text = fs::read_to_string(workspace.join(".west/config")).unwrap_or_default();
    let mut in_manifest = false;
    let mut rel = None;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            in_manifest = trimmed.eq_ignore_ascii_case("[manifest]");
            continue;
        }
        if in_manifest {
            if let Some((key, value)) = trimmed.split_once('=') {
                if key.trim().eq_ignore_ascii_case("path") {
                    let value = value.trim();
                    if !value.is_empty() {
                        rel = Some(value.to_string());
                        break;
                    }
                }
            }
        }
    }
    workspace.join(rel.unwrap_or_else(|| "zephyr".into()))
}

pub(crate) fn same_path(a: &str, b: &str) -> bool {
    let normalize = |raw: &str| -> String {
        let path = Path::new(raw.trim().trim_matches('"'));
        dunce::canonicalize(path)
            .map(|p| p.display().to_string())
            .unwrap_or_else(|_| raw.replace('\\', "/"))
            .replace('\\', "/")
            .trim_end_matches('/')
            .to_string()
    };
    normalize(a).eq_ignore_ascii_case(&normalize(b))
}

pub fn probe(
    input: &BTreeMap<String, String>,
    project: Option<&Path>,
    cancel: &AtomicBool,
) -> EnvSnapshot {
    let normalized: BTreeMap<String, String> = input
        .iter()
        .map(|(key, value)| (key.clone(), value.trim().to_string()))
        .collect();
    let mut checks = validate(normalized.clone());
    let resolved = resolved_map(&checks, &normalized);
    let mut paths: BTreeMap<String, String> = BTreeMap::new();
    let mut exes: BTreeMap<String, String> = BTreeMap::new();
    for (key, path) in &resolved {
        let text = path.display().to_string();
        if matches!(key.as_str(), "workspace" | "source" | "sdk" | "venv") {
            paths.insert(key.clone(), text);
        } else {
            exes.insert(key.clone(), text);
        }
    }

    let mut env_map: BTreeMap<String, String> = BTreeMap::new();
    if let Some(path) = paths.get("source") {
        env_map.insert("ZEPHYR_BASE".into(), path.clone());
    }
    if let Some(path) = paths.get("sdk") {
        env_map.insert("ZEPHYR_SDK_INSTALL_DIR".into(), path.clone());
    }
    if let Some(path) = paths.get("venv") {
        env_map.insert("VIRTUAL_ENV".into(), path.clone());
    }

    let exe_names = [
        ("python", "python.exe"),
        ("west", "west.exe"),
        ("cmake", "cmake.exe"),
        ("ninja", "ninja.exe"),
        ("programmer", "STM32_Programmer_CLI.exe"),
    ];
    let existing_path: Vec<PathBuf> = std::env::var_os("PATH")
        .map(|value| std::env::split_paths(&value).collect())
        .unwrap_or_default();
    let mut conflicts: BTreeMap<String, String> = BTreeMap::new();
    let mut tools: BTreeMap<String, ToolInfo> = BTreeMap::new();
    for (key, exe_name) in exe_names {
        let Some(selected) = exes.get(key).cloned() else {
            continue;
        };
        // A venv typically coexists with a system Python. check_tools still
        // rejects actual shadowing in the child process search order.
        let conflict = if key == "python" {
            None
        } else {
            existing_path.iter().find_map(|dir| {
                let candidate = dir.join(exe_name);
                if !candidate.is_file() {
                    return None;
                }
                let found = canonical(&candidate).ok()?;
                (!found.display().to_string().eq_ignore_ascii_case(&selected))
                    .then(|| format!("系统 PATH 中存在另一份 {exe_name}：{}", found.display()))
            })
        };
        if let Some(message) = &conflict {
            conflicts.insert(key.to_string(), message.clone());
            if let Some(check) = checks.get_mut(key) {
                check.conflict = Some(message.clone());
            }
        }
        tools.insert(
            key.to_string(),
            ToolInfo {
                path: selected,
                version: None,
                conflict,
            },
        );
    }
    let path_prefix = child_dirs(&tools, &paths);

    for key in ["python", "west"] {
        if let Some(check) = checks.get_mut(key) {
            if check.path.is_none() {
                if let Some(info) = tools.get(key) {
                    check.path = Some(info.path.clone());
                    check.message = "由虚拟环境自动解析".into();
                }
            }
        }
    }

    let mut tool_launch_error: BTreeMap<String, String> = BTreeMap::new();
    for (key, _) in exe_names {
        let Some(tool_path) = tools.get(key).map(|tool| tool.path.clone()) else {
            continue;
        };
        let outcome = probe_version(
            cancel,
            &tool_path,
            key == "programmer",
            &env_map,
            &path_prefix,
        );
        match outcome {
            Ok(version) => {
                if let Some(info) = tools.get_mut(key) {
                    info.version = version.clone();
                }
                if let Some(check) = checks.get_mut(key) {
                    check.version = version;
                }
            }
            Err(message) => {
                tool_launch_error.insert(key.to_string(), message.clone());
                if let Some(check) = checks.get_mut(key) {
                    check.message = format!("版本探测失败：{message}");
                    check.detail = Some(message);
                }
            }
        }
    }

    let west_exe = exes.get("west").cloned();
    let configured_ws = paths.get("workspace").cloned();
    let configured_src = paths.get("source").cloned();
    let project_dir = project.map(|path| path.to_path_buf());

    let mut west = WestInfo {
        present: west_exe.is_some(),
        version: tools.get("west").and_then(|tool| tool.version.clone()),
        ..WestInfo::default()
    };
    let west_cwd: Option<PathBuf> = configured_ws
        .as_ref()
        .map(|path| PathBuf::from(path.as_str()))
        .or_else(|| project_dir.clone());
    let mut workspace = WorkspaceInfo {
        configured: configured_ws.clone(),
        source: configured_src.clone(),
        ..WorkspaceInfo::default()
    };
    let mut boards: Vec<String> = Vec::new();
    let west_launch_ok = west_exe.is_some() && !tool_launch_error.contains_key("west");

    if let Some(exe_path) = west_exe.as_ref().filter(|_| west_launch_ok) {
        if let Some(cwd) = &west_cwd {
            let output = run_capture(
                prepared(exe_path, &["topdir"], Some(cwd), &env_map, &path_prefix),
                Duration::from_secs(20),
                cancel,
            );
            match output {
                Ok(captured) if !captured.timed_out && captured.code == Some(0) => {
                    if let Some(top_raw) = first_line(&captured.stdout) {
                        let top_path = canonical(Path::new(&top_raw))
                            .map(|path| path.display().to_string())
                            .unwrap_or(top_raw);
                        workspace.topdir = Some(top_path.clone());
                        match &configured_ws {
                            Some(expected) => {
                                if same_path(&top_path, expected) {
                                    workspace.ok = true;
                                    workspace.message = format!("工作区有效 · {top_path}");
                                } else {
                                    workspace.ok = false;
                                    workspace.message = format!(
                                        "west topdir 返回 {top_path}，与所选工作区 {expected} 不一致"
                                    );
                                }
                            }
                            None => {
                                workspace.ok = true;
                                workspace.message =
                                    format!("已通过 west topdir 识别工作区 · {top_path}");
                            }
                        }
                    } else {
                        workspace.ok = false;
                        workspace.message = "west topdir 未返回路径".into();
                    }
                }
                Ok(captured) if captured.timed_out => {
                    workspace.ok = false;
                    workspace.message = "west topdir 超时".into();
                }
                Ok(captured) => {
                    let detail = first_line(&captured.stderr)
                        .or_else(|| first_line(&captured.stdout))
                        .unwrap_or_else(|| format!("退出码 {:?}", captured.code));
                    workspace.ok = false;
                    workspace.message = format!("west topdir 失败：{detail}");
                }
                Err(error) => {
                    workspace.ok = false;
                    workspace.message = format!("west topdir 无法启动：{error}");
                }
            }
        } else {
            workspace.ok = false;
            workspace.message = "未选择 West 工作区，且没有活动工程目录".into();
        }

        if workspace.ok {
            if let (Some(ws_root), Some(src_root)) = (&workspace.topdir, &configured_src) {
                let expected = manifest_source(Path::new(ws_root));
                let expected_text = expected.display().to_string();
                workspace.expected_source = Some(expected_text.clone());
                if !same_path(&expected_text, src_root) {
                    workspace.ok = false;
                    workspace.message = format!(
                        "工作区 {ws_root} 指向源码 {expected_text}，与所选 Zephyr 源码 {src_root} 不一致"
                    );
                }
            }
        }

        let cwd_opt = workspace
            .topdir
            .as_ref()
            .map(|path| PathBuf::from(path.as_str()))
            .or_else(|| west_cwd.clone());
        let mut build_ext = false;
        let mut flash_ext = false;
        let mut notes: Vec<String> = Vec::new();
        if let Some(cwd) = &cwd_opt {
            match run_capture(
                prepared(
                    exe_path,
                    &["help", "build"],
                    Some(cwd),
                    &env_map,
                    &path_prefix,
                ),
                Duration::from_secs(20),
                cancel,
            ) {
                Ok(captured) if !captured.timed_out && captured.code == Some(0) => build_ext = true,
                Ok(captured) => {
                    let why = if captured.timed_out {
                        "超时".into()
                    } else {
                        first_line(&captured.stderr)
                            .or_else(|| first_line(&captured.stdout))
                            .unwrap_or_else(|| format!("退出码 {:?}", captured.code))
                    };
                    notes.push(format!("缺少 build 扩展（west help build 失败：{why}）"));
                }
                Err(error) => notes.push(format!("west help build 无法启动：{error}")),
            }
            match run_capture(
                prepared(
                    exe_path,
                    &["flash", "--help"],
                    Some(cwd),
                    &env_map,
                    &path_prefix,
                ),
                Duration::from_secs(20),
                cancel,
            ) {
                Ok(captured) if !captured.timed_out && captured.code == Some(0) => {
                    flash_ext = captured.stdout.contains("--no-rebuild");
                    if !flash_ext {
                        notes.push("west flash 不支持 --no-rebuild，已禁用烧录".to_owned());
                    }
                }
                Ok(captured) => {
                    let why = if captured.timed_out {
                        "超时".into()
                    } else {
                        first_line(&captured.stderr)
                            .or_else(|| first_line(&captured.stdout))
                            .unwrap_or_else(|| format!("退出码 {:?}", captured.code))
                    };
                    notes.push(format!("缺少 flash 扩展（west flash --help 失败：{why}）"));
                }
                Err(error) => notes.push(format!("west flash --help 无法启动：{error}")),
            }
        } else {
            notes.push("缺少可运行 west 的工作目录（West 工作区或工程目录）".into());
        }
        west.build_ok = build_ext;
        west.flash_ok = flash_ext;
        west.message = if build_ext && flash_ext {
            "west 支持 build 与 flash".into()
        } else {
            notes.join("；")
        };

        if let Some(cwd) = &cwd_opt {
            if build_ext || workspace.ok {
                if let Ok(captured) = run_capture(
                    prepared(exe_path, &["boards"], Some(cwd), &env_map, &path_prefix),
                    Duration::from_secs(30),
                    cancel,
                ) {
                    if !captured.timed_out && captured.code == Some(0) {
                        for line in captured.stdout.lines() {
                            let name = line.trim();
                            if !name.is_empty()
                                && !name.contains(char::is_whitespace)
                                && name.chars().all(|c| {
                                    c.is_ascii_alphanumeric()
                                        || matches!(c, '_' | '-' | '/' | '.' | '@' | '+')
                                })
                            {
                                boards.push(name.to_string());
                            }
                        }
                        boards.sort();
                        boards.dedup();
                    }
                }
            }
        }
    } else {
        workspace.ok = false;
        workspace.message = if west_exe.is_none() {
            "未配置 west，无法核对工作区".into()
        } else {
            format!(
                "west 无法执行：{}",
                tool_launch_error.get("west").cloned().unwrap_or_default()
            )
        };
        west.message = workspace.message.clone();
    }

    if let Some(check) = checks.get_mut("west") {
        if west.present {
            check.detail = Some(west.message.clone());
        } else if check.path.is_none() && check.message == "未配置" {
            check.detail = Some("未配置 west，无法探测工作区与板卡".into());
        }
    }
    if let Some(check) = checks.get_mut("workspace") {
        if configured_ws.is_some() {
            check.detail = Some(workspace.message.clone());
        }
    }
    if let Some(check) = checks.get_mut("source") {
        if workspace.expected_source.is_some() && !workspace.ok {
            check.detail = Some(workspace.message.clone());
        }
    }

    let required: [(&str, &str); 6] = [
        ("source", "Zephyr 源码"),
        ("sdk", "Zephyr SDK"),
        ("python", "Python"),
        ("west", "west"),
        ("cmake", "CMake"),
        ("ninja", "Ninja"),
    ];
    let mut missing: Vec<&str> = Vec::new();
    for (key, label) in required {
        if !exes.contains_key(key) && !paths.contains_key(key) {
            missing.push(label);
        }
    }
    let mut blockers: Vec<String> = Vec::new();
    for key in ["workspace", "venv"] {
        if normalized.get(key).is_some_and(|v| !v.is_empty()) && !paths.contains_key(key) {
            blockers.push(format!("指定的 {key} 无效，请检查手选路径"));
        }
    }
    if !missing.is_empty() {
        blockers.push(format!(
            "未配置或路径无效：{}（请在「Zephyr 环境」中修正）",
            missing.join("、")
        ));
    }
    for (key, label) in [("python", "Python"), ("cmake", "CMake"), ("ninja", "Ninja")] {
        if let Some(message) = tool_launch_error.get(key) {
            blockers.push(format!("{label} 无法执行：{message}"));
        }
    }
    if west.present && !west.build_ok {
        blockers.push(format!("west 不可构建：{}", west.message));
    }
    if west.present && !workspace.ok {
        blockers.push(format!("West 工作区不可用：{}", workspace.message));
    }
    let build_ok = blockers.is_empty();
    let build_message = if build_ok {
        "环境可构建".to_string()
    } else {
        blockers.join("；")
    };

    let mut flash_blockers: Vec<String> = Vec::new();
    if !build_ok {
        flash_blockers.push("构建环境未就绪".into());
    }
    if west.present && !west.flash_ok {
        flash_blockers.push(format!("west 不可烧录：{}", west.message));
    }
    if !exes.contains_key("programmer") {
        flash_blockers.push("缺少 STM32CubeProgrammer（仅阻止 Flash，不影响 Build）".into());
    } else if let Some(message) = tool_launch_error.get("programmer") {
        flash_blockers.push(format!("STM32CubeProgrammer 无法执行：{message}"));
    }
    let flash_ok = flash_blockers.is_empty();
    let flash_message = if flash_ok {
        "烧录工具已就绪".to_string()
    } else {
        flash_blockers.join("；")
    };

    let created_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);

    let mut snapshot = EnvSnapshot {
        id: String::new(),
        created_at,
        inputs: normalized,
        tools,
        paths,
        env: env_map,
        path_prefix,
        conflicts,
        workspace,
        west,
        boards,
        build_ok,
        build_message,
        flash_ok,
        flash_message,
        checks,
    };
    if snapshot.build_ok {
        if let Err(reason) = check_tools(&snapshot) {
            snapshot.build_ok = false;
            snapshot.flash_ok = false;
            snapshot.build_message = reason;
            snapshot.flash_message = "构建环境未就绪".into();
        }
    }
    snapshot
}
