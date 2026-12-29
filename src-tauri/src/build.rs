use crate::{
    environment::{same_path, EnvSnapshot},
    workspace::{check_name, err, is_link, Result, Scope},
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

#[derive(Deserialize, Serialize, Clone, Debug, Default, PartialEq)]
pub struct BuildConfig {
    pub name: String,
    #[serde(default)]
    pub env: String,
    #[serde(default)]
    pub app: String,
    #[serde(default)]
    pub board: String,
    #[serde(default)]
    pub dir: String,
    #[serde(default)]
    pub runner: String,
}

#[derive(Serialize, Clone, Debug, Default)]
pub struct CacheCheck {
    pub dir: String,
    pub exists: bool,
    pub empty: bool,
    pub cache_path: Option<String>,
    pub entries: BTreeMap<String, String>,
    pub messages: Vec<String>,
    pub ok: bool,
    pub clean_allowed: bool,
}

#[derive(Serialize, Clone, Debug)]
pub struct Diagnostic {
    pub raw_path: String,
    pub line: u32,
    pub column: Option<u32>,
    pub severity: String,
    pub message: String,
    pub scope: Option<Scope>,
    pub relative: Option<String>,
}

#[derive(Serialize, Clone, Debug)]
pub struct ArtifactInfo {
    pub path: String,
    pub bytes: u64,
    pub sha256: String,
}

#[derive(Serialize, Clone, Debug)]
pub struct SectionStat {
    pub name: String,
    pub size: u64,
    pub kind: String,
}

#[derive(Serialize, Clone, Debug, Default)]
pub struct ImageStats {
    pub elf: Option<ArtifactInfo>,
    pub hex: Option<ArtifactInfo>,
    pub runner: Option<String>,
    pub flash_bytes: Option<u64>,
    pub ram_bytes: Option<u64>,
    pub sections: Vec<SectionStat>,
    pub notes: Vec<String>,
}

pub struct ResolvedBuild {
    pub project_root: PathBuf,
    pub app_rel: String,
    pub build_dir: PathBuf,
    pub dir_rel: String,
    pub cache: CacheCheck,
}

fn norm_key(path: &Path) -> String {
    path.to_string_lossy()
        .replace('\\', "/")
        .trim_end_matches('/')
        .to_lowercase()
}

fn raw_key(raw: &str) -> String {
    let trimmed = raw.trim().trim_matches('"');
    let path = Path::new(trimmed);
    if let Ok(canon) = dunce::canonicalize(path) {
        return norm_key(&canon);
    }
    trimmed
        .replace('\\', "/")
        .trim_end_matches('/')
        .to_lowercase()
}

fn same_key(a: &str, b: &str) -> bool {
    raw_key(a) == raw_key(b) || same_path(a, b)
}

fn is_within(child_key: &str, parent_key: &str) -> bool {
    child_key == parent_key || child_key.starts_with(&format!("{parent_key}/"))
}

fn check_relative_rel(
    root: &Path,
    raw: &str,
    label: &str,
    allow_dot: bool,
) -> Result<(PathBuf, String)> {
    let normalized = raw.trim().replace('\\', "/");
    if normalized.is_empty() {
        return Err(format!("请填写{label}"));
    }
    if normalized.starts_with('/') || normalized.starts_with("//") || normalized.contains(':') {
        return Err(format!("{label}必须是工程根下的相对路径"));
    }
    if normalized == "." {
        if allow_dot {
            return Ok((root.to_path_buf(), ".".into()));
        }
        return Err(format!("{label}不能指向工程根目录"));
    }
    let mut parts = Vec::new();
    for part in normalized.split('/') {
        if part.is_empty() || part == "." {
            continue;
        }
        if part == ".." {
            return Err(format!("{label}不能包含上层目录（..）"));
        }
        check_name(part)?;
        parts.push(part.to_string());
    }
    if parts.is_empty() {
        return Err(format!("请填写有效的{label}"));
    }
    let mut current = root.to_path_buf();
    for (idx, part) in parts.iter().enumerate() {
        current.push(part);
        if let Ok(meta) = fs::symlink_metadata(&current) {
            if is_link(&meta) {
                return Err(format!("{label}不允许通过链接或目录联接访问"));
            }
            if !meta.is_dir() && idx + 1 < parts.len() {
                return Err(format!("{label}中包含非目录路径：{part}"));
            }
        }
    }
    Ok((current, parts.join("/")))
}

fn parse_cache(path: &Path) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    let Ok(text) = fs::read_to_string(path) else {
        return map;
    };
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("//") || trimmed.starts_with('#') {
            continue;
        }
        let Some((key_part, value)) = trimmed.split_once('=') else {
            continue;
        };
        let key = key_part.split(':').next().unwrap_or("").trim();
        if !key.is_empty() {
            map.insert(key.to_string(), value.trim().to_string());
        }
    }
    map
}

fn board_matches(configured: &str, cached: &str, actual: &str) -> bool {
    // Zephyr may expand a short board name with its default SoC. Never accept
    // arbitrary qualifiers merely because they share the board prefix.
    let cfg = configured.trim();
    let cached = cached.trim();
    !cached.is_empty()
        && !actual.is_empty()
        && (cfg == cached || cfg == actual)
        && (actual == cached
            || actual
                .strip_prefix(cached)
                .is_some_and(|s| s.starts_with('/') && !cached.contains('/')))
}

pub fn regular(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| m.is_file() && !is_link(&m))
}

#[test]
fn board_qualifiers_must_match_generated_target() {
    let full = "nucleo_g474re/stm32g474xx";
    let short = "nucleo_g474re";
    assert!(board_matches(short, short, full));
    assert!(board_matches(full, short, full));
    assert!(!board_matches("nucleo_g474re/wrong", short, full));
    assert!(!board_matches(short, short, ""));
    assert!(!board_matches(short, short, "another/board"));
}

fn check_cached_path(
    cache: &BTreeMap<String, String>,
    key: &str,
    expected: Option<&str>,
    messages: &mut Vec<String>,
    entries: &mut BTreeMap<String, String>,
) {
    let found = cache.get(key).map(|value| value.trim().trim_matches('"'));
    if let Some(value) = found {
        entries.insert(key.to_string(), value.to_string());
    }
    let Some(expected) = expected.filter(|value| !value.trim().is_empty()) else {
        return;
    };
    match found {
        Some(actual) if same_key(actual, expected) => {}
        Some(actual) => messages.push(format!(
            "{key} 与当前环境不一致：缓存为 {actual}，当前选择为 {expected}"
        )),
        None => messages.push(format!("缓存缺少 {key}，无法确认是否属于当前配置")),
    }
}

fn validate_cache(
    config: &BuildConfig,
    app_dir: &Path,
    build_dir: &Path,
    snapshot: &EnvSnapshot,
    exists: bool,
    empty: bool,
) -> CacheCheck {
    let mut check = CacheCheck {
        dir: build_dir.display().to_string(),
        exists,
        empty,
        cache_path: None,
        entries: BTreeMap::new(),
        messages: Vec::new(),
        ok: true,
        clean_allowed: false,
    };
    if !exists {
        return check;
    }
    if empty {
        return check;
    }
    let cache_path = build_dir.join("CMakeCache.txt");
    if !regular(&cache_path) {
        check.messages.push(
            "构建目录非空且缺少 CMakeCache.txt；首版不会清空未知目录，请改选空构建目录。".into(),
        );
        check.ok = false;
        return check;
    }
    check.cache_path = Some(cache_path.display().to_string());
    let cache = parse_cache(&cache_path);
    if cache.is_empty() {
        check
            .messages
            .push("CMakeCache.txt 无法解析或为空，拒绝复用该构建目录。".into());
        check.ok = false;
        return check;
    }
    let zephyr = build_dir.join("zephyr");
    if !fs::symlink_metadata(&zephyr).is_ok_and(|m| m.is_dir() && !is_link(&m))
        || !regular(&build_dir.join("build.ninja"))
    {
        check
            .messages
            .push("缺少有效的 Zephyr/Ninja 构建目录，请另选空目录".into());
        check.ok = false;
        return check;
    }
    let config_file = zephyr.join(".config");
    let target = if regular(&config_file) {
        fs::read_to_string(config_file).ok().and_then(|text| {
            text.lines().find_map(|line| {
                line.strip_prefix("CONFIG_BOARD_TARGET=")
                    .map(|v| v.trim_matches('"').to_string())
            })
        })
    } else {
        None
    }
    .unwrap_or_default();
    check
        .entries
        .insert("CONFIG_BOARD_TARGET".into(), target.clone());
    match cache.get("BOARD") {
        Some(value) => {
            check.entries.insert("BOARD".into(), value.clone());
            if !board_matches(&config.board, value, &target) {
                check.messages.push(format!(
                    "BOARD 冲突：缓存为 {value}，实际目标为 {target}，当前配置为 {}",
                    config.board.trim()
                ));
            }
        }
        None => check
            .messages
            .push("缓存缺少 BOARD，无法确认目标板卡".into()),
    }

    let source = snapshot.paths.get("source").map(String::as_str);
    let sdk = snapshot.paths.get("sdk").map(String::as_str);
    let python = snapshot.tools.get("python").map(|tool| tool.path.as_str());
    let cmake = snapshot.tools.get("cmake").map(|tool| tool.path.as_str());
    let ninja = snapshot.tools.get("ninja").map(|tool| tool.path.as_str());
    check_cached_path(
        &cache,
        "ZEPHYR_BASE",
        source,
        &mut check.messages,
        &mut check.entries,
    );
    check_cached_path(
        &cache,
        "ZEPHYR_SDK_INSTALL_DIR",
        sdk,
        &mut check.messages,
        &mut check.entries,
    );
    check_cached_path(
        &cache,
        "WEST_PYTHON",
        python,
        &mut check.messages,
        &mut check.entries,
    );
    check_cached_path(
        &cache,
        "CMAKE_COMMAND",
        cmake,
        &mut check.messages,
        &mut check.entries,
    );
    check_cached_path(
        &cache,
        "CMAKE_MAKE_PROGRAM",
        ninja,
        &mut check.messages,
        &mut check.entries,
    );
    for (key, expected) in [
        ("APPLICATION_SOURCE_DIR", app_dir),
        ("CMAKE_HOME_DIRECTORY", app_dir),
        ("CMAKE_CACHEFILE_DIR", build_dir),
        ("APPLICATION_BINARY_DIR", build_dir),
    ] {
        check_cached_path(
            &cache,
            key,
            Some(&expected.to_string_lossy()),
            &mut check.messages,
            &mut check.entries,
        );
    }
    check_cached_path(
        &cache,
        "WEST_TOPDIR",
        snapshot.workspace.topdir.as_deref(),
        &mut check.messages,
        &mut check.entries,
    );
    check.ok = check.messages.is_empty();
    check.clean_allowed = check.ok && exists && !empty;
    check
}

pub fn prepare(
    project_root: &Path,
    config: &BuildConfig,
    snapshot: &EnvSnapshot,
) -> Result<ResolvedBuild> {
    if config.name.trim().is_empty() {
        return Err("请填写构建配置名称".into());
    }
    if config.board.trim().is_empty() {
        return Err("请填写或选择板目标（例如 nucleo_g474re）".into());
    }
    if config.board.trim().chars().any(char::is_whitespace) {
        return Err("板目标不能包含空白字符".into());
    }
    let root = dunce::canonicalize(project_root).map_err(err)?;
    let (app_dir, app_rel) = check_relative_rel(&root, &config.app, "应用目录", true)?;
    let meta =
        fs::metadata(&app_dir).map_err(|_| format!("应用目录不存在：{}", app_dir.display()))?;
    if !meta.is_dir() {
        return Err("应用目录不是文件夹".into());
    }

    let (build_dir, dir_rel) = check_relative_rel(&root, &config.dir, "构建目录", false)?;
    if is_within(&norm_key(&app_dir), &norm_key(&build_dir)) {
        return Err("构建目录不能包含应用源码目录".into());
    }
    if app_rel.starts_with('-') || dir_rel.starts_with('-') || config.board.starts_with('-') {
        return Err("目录和板目标不能以 - 开头".into());
    }
    let root_key = norm_key(&root);
    let dir_key = norm_key(&build_dir);
    if dir_key == root_key {
        return Err("构建目录不能占用工程根目录".into());
    }
    if let Some(source) = snapshot.paths.get("source") {
        let src_key = raw_key(source);
        if !src_key.is_empty() && (is_within(&dir_key, &src_key) || is_within(&src_key, &dir_key)) {
            return Err(format!(
                "构建目录不能使用已关联的 Zephyr 源码目录：{source}"
            ));
        }
    }

    let exists = build_dir.try_exists().map_err(err)?;
    let mut empty = false;
    if exists {
        let meta = fs::symlink_metadata(&build_dir).map_err(err)?;
        if is_link(&meta) {
            return Err("构建目录不允许是链接或目录联接".into());
        }
        if !meta.is_dir() {
            return Err("构建目录位置已被同名文件占用".into());
        }
        let canon = dunce::canonicalize(&build_dir).map_err(err)?;
        if norm_key(&canon) != dir_key {
            return Err("构建目录解析结果偏离工程目录".into());
        }
        empty = fs::read_dir(&build_dir).map_err(err)?.next().is_none();
    }
    let cache = validate_cache(config, &app_dir, &build_dir, snapshot, exists, empty);
    Ok(ResolvedBuild {
        project_root: root,
        app_rel,
        build_dir,
        dir_rel,
        cache,
    })
}

// Digest and validate the exact same bytes even if another process rewrites the file.
fn read_artifact(path: &Path) -> Result<(ArtifactInfo, Vec<u8>)> {
    if !regular(path) {
        return Err(format!("镜像缺失或不是普通文件：{}", path.display()));
    }
    let data = fs::read(path).map_err(err)?;
    let sha256 = Sha256::digest(&data)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    Ok((
        ArtifactInfo {
            path: path.display().to_string(),
            bytes: data.len() as u64,
            sha256,
        },
        data,
    ))
}

fn read_u16(data: &[u8], offset: usize, big: bool) -> Option<u16> {
    let bytes: [u8; 2] = data.get(offset..offset + 2)?.try_into().ok()?;
    Some(if big {
        u16::from_be_bytes(bytes)
    } else {
        u16::from_le_bytes(bytes)
    })
}

fn read_u32(data: &[u8], offset: usize, big: bool) -> Option<u32> {
    let bytes: [u8; 4] = data.get(offset..offset + 4)?.try_into().ok()?;
    Some(if big {
        u32::from_be_bytes(bytes)
    } else {
        u32::from_le_bytes(bytes)
    })
}

fn read_u64(data: &[u8], offset: usize, big: bool) -> Option<u64> {
    let bytes: [u8; 8] = data.get(offset..offset + 8)?.try_into().ok()?;
    Some(if big {
        u64::from_be_bytes(bytes)
    } else {
        u64::from_le_bytes(bytes)
    })
}

struct ElfSection {
    name_offset: u32,
    kind: u32,
    flags: u64,
    size: u64,
}

fn parse_elf(data: &[u8]) -> Result<(u64, u64, Vec<SectionStat>)> {
    if data.len() < 52 || &data[0..4] != b"\x7fELF" {
        return Err("不是有效的 ELF 文件".into());
    }
    let is64 = match data[4] {
        1 => false,
        2 => true,
        _ => return Err("未知 ELF 位数".into()),
    };
    let big = match data[5] {
        1 => false,
        2 => true,
        _ => return Err("未知 ELF 字节序".into()),
    };
    let (shoff, shentsize, shnum, shstrndx) = if is64 {
        (
            read_u64(data, 40, big).ok_or("ELF 头不完整")? as usize,
            read_u16(data, 58, big).ok_or("ELF 头不完整")? as usize,
            read_u16(data, 60, big).ok_or("ELF 头不完整")? as usize,
            read_u16(data, 62, big).ok_or("ELF 头不完整")? as usize,
        )
    } else {
        (
            read_u32(data, 32, big).ok_or("ELF 头不完整")? as usize,
            read_u16(data, 46, big).ok_or("ELF 头不完整")? as usize,
            read_u16(data, 48, big).ok_or("ELF 头不完整")? as usize,
            read_u16(data, 50, big).ok_or("ELF 头不完整")? as usize,
        )
    };
    if shnum == 0 || shstrndx >= shnum || shentsize < if is64 { 64 } else { 40 } {
        return Err("ELF 段表信息无效".into());
    }
    let table_end = shoff.saturating_add(shentsize.saturating_mul(shnum));
    if table_end > data.len() {
        return Err("ELF 段表越界".into());
    }
    let mut sections = Vec::with_capacity(shnum);
    for index in 0..shnum {
        let base = shoff + index * shentsize;
        let (name_offset, kind, flags, size) = if is64 {
            (
                read_u32(data, base, big).ok_or("ELF 段头不完整")?,
                read_u32(data, base + 4, big).ok_or("ELF 段头不完整")?,
                read_u64(data, base + 8, big).ok_or("ELF 段头不完整")?,
                read_u64(data, base + 32, big).ok_or("ELF 段头不完整")?,
            )
        } else {
            (
                read_u32(data, base, big).ok_or("ELF 段头不完整")?,
                read_u32(data, base + 4, big).ok_or("ELF 段头不完整")?,
                read_u32(data, base + 8, big).ok_or("ELF 段头不完整")? as u64,
                read_u32(data, base + 20, big).ok_or("ELF 段头不完整")? as u64,
            )
        };
        sections.push(ElfSection {
            name_offset,
            kind,
            flags,
            size,
        });
    }
    let str_header = &sections[shstrndx];
    let str_base = if is64 {
        read_u64(data, shoff + shstrndx * shentsize + 24, big).ok_or("ELF 字符串表无效")? as usize
    } else {
        read_u32(data, shoff + shstrndx * shentsize + 16, big).ok_or("ELF 字符串表无效")? as usize
    };
    let str_size = str_header.size as usize;
    if str_base.saturating_add(str_size) > data.len() {
        return Err("ELF 字符串表越界".into());
    }
    let strtab = &data[str_base..str_base + str_size];
    let mut flash = 0u64;
    let mut ram = 0u64;
    let mut out = Vec::new();
    const SHF_WRITE: u64 = 0x1;
    const SHF_ALLOC: u64 = 0x2;
    const SHT_NOBITS: u32 = 8;
    for (index, sec) in sections.iter().enumerate() {
        if index == 0 || sec.size == 0 {
            continue;
        }
        let start = sec.name_offset as usize;
        if start >= strtab.len() {
            continue;
        }
        let end = strtab[start..]
            .iter()
            .position(|&b| b == 0)
            .map(|pos| start + pos)
            .unwrap_or(strtab.len());
        let name = String::from_utf8_lossy(&strtab[start..end]).into_owned();
        let alloc = sec.flags & SHF_ALLOC != 0;
        let write = sec.flags & SHF_WRITE != 0;
        let nobits = sec.kind == SHT_NOBITS;
        if alloc && !nobits {
            flash = flash.saturating_add(sec.size);
        }
        if alloc && (write || nobits) {
            ram = ram.saturating_add(sec.size);
        }
        if alloc {
            let kind = if !nobits && write {
                "flash+ram"
            } else if !nobits {
                "flash"
            } else {
                "ram"
            };
            out.push(SectionStat {
                name,
                size: sec.size,
                kind: kind.into(),
            });
        }
    }
    out.sort_by_key(|s| std::cmp::Reverse(s.size));
    out.truncate(40);
    Ok((flash, ram, out))
}

pub fn inspect_image(build_dir: &Path) -> ImageStats {
    let dir = build_dir.join("zephyr");
    let mut stats = ImageStats {
        runner: crate::image::runner(&dir.join("runners.yaml")),
        ..Default::default()
    };
    if stats.runner.is_none() {
        stats
            .notes
            .push("runners.yaml 缺少明确的默认烧录器或对应的 ELF / HEX 输出".into());
    }
    let elf = read_artifact(&dir.join("zephyr.elf")).map(|(info, data)| {
        stats.elf = Some(info);
        data
    });
    let hex = read_artifact(&dir.join("zephyr.hex")).map(|(info, data)| {
        stats.hex = Some(info);
        data
    });
    if let Err(error) = &hex {
        stats.notes.push(error.clone());
    }
    match elf {
        Err(error) => stats.notes.push(error),
        Ok(data) => match parse_elf(&data) {
            Err(error) => stats.notes.push(format!("解析 ELF 段信息失败：{error}")),
            Ok((flash, ram, sections)) => {
                stats.flash_bytes = Some(flash);
                stats.ram_bytes = Some(ram);
                stats.sections = sections;
                if let Ok(hex) = hex {
                    if let Err(error) = crate::image::verify(&data, &hex) {
                        stats.notes.push(error);
                    }
                }
            }
        },
    }
    stats
}

fn map_path_to_scope(
    candidate: &Path,
    project_scope: &Scope,
    source_scope: Option<&Scope>,
) -> Option<(Scope, String)> {
    let path_key = norm_key(candidate);
    let project_key = raw_key(&project_scope.root);
    if path_key.starts_with(&format!("{project_key}/")) {
        let relative = path_key[project_key.len() + 1..].to_string();
        if !relative.is_empty() {
            return Some((project_scope.clone(), relative));
        }
    }
    if let Some(source) = source_scope {
        let source_key = raw_key(&source.root);
        if path_key.starts_with(&format!("{source_key}/")) {
            let relative = path_key[source_key.len() + 1..].to_string();
            if !relative.is_empty() {
                return Some((source.clone(), relative));
            }
        }
    }
    None
}

pub fn parse_diagnostic(
    text: &str,
    cwd: &Path,
    project_scope: &Scope,
    source_scope: Option<&Scope>,
) -> Option<Diagnostic> {
    let bytes = text.as_bytes();
    let mut search_from = 0usize;
    while let Some(found) = text[search_from..].find(':') {
        let colon = search_from + found;
        let line_start = colon + 1;
        let mut j = line_start;
        while j < bytes.len() && bytes[j].is_ascii_digit() {
            j += 1;
        }
        if j == line_start || j >= bytes.len() || bytes[j] != b':' {
            search_from = colon + 1;
            continue;
        }
        let line: u32 = match text[line_start..j].parse() {
            Ok(value) if value > 0 => value,
            _ => {
                search_from = colon + 1;
                continue;
            }
        };
        let after_line_colon = j + 1;
        let mut k = after_line_colon;
        let digits_start = k;
        while k < bytes.len() && bytes[k].is_ascii_digit() {
            k += 1;
        }
        let (column, after_colon) = if k > digits_start {
            if k < bytes.len() && bytes[k] == b':' {
                (text[digits_start..k].parse::<u32>().ok(), k + 1)
            } else {
                search_from = colon + 1;
                continue;
            }
        } else {
            (None, after_line_colon)
        };
        let rest = &text[after_colon..];
        if rest.is_empty() || !rest.starts_with([' ', '\t']) {
            search_from = colon + 1;
            continue;
        }
        let trimmed = rest.trim_start();
        let (severity, message) = if let Some(msg) = trimmed.strip_prefix("fatal error:") {
            ("error", msg.trim())
        } else if let Some(msg) = trimmed.strip_prefix("error:") {
            ("error", msg.trim())
        } else if let Some(msg) = trimmed.strip_prefix("warning:") {
            ("warning", msg.trim())
        } else if let Some(msg) = trimmed.strip_prefix("note:") {
            ("note", msg.trim())
        } else {
            search_from = colon + 1;
            continue;
        };
        let mut raw_path = text[..colon].trim();
        if let Some(stripped) = raw_path.strip_prefix("In file included from ") {
            raw_path = stripped.trim();
        }
        if raw_path.is_empty() || raw_path.len() > 1024 {
            search_from = colon + 1;
            continue;
        }
        let raw_path = raw_path.trim_matches('"').to_string();
        let path_obj = Path::new(&raw_path);
        let mut mapped = None;
        let mut resolved: Option<PathBuf> = None;
        if path_obj.is_absolute() {
            if let Ok(canon) = dunce::canonicalize(path_obj) {
                resolved = Some(canon);
            } else {
                resolved = Some(path_obj.to_path_buf());
            }
        } else {
            for base in [cwd, Path::new(&project_scope.root)] {
                let candidate = base.join(path_obj);
                if candidate.is_file() {
                    if let Ok(canon) = dunce::canonicalize(&candidate) {
                        resolved = Some(canon);
                        break;
                    }
                }
            }
        }
        if let Some(path) = resolved {
            mapped = map_path_to_scope(&path, project_scope, source_scope);
        }
        if mapped.is_none() {
            let lexical = raw_path.replace('\\', "/");
            let lower = lexical.to_lowercase();
            let project_key = raw_key(&project_scope.root);
            if lower.starts_with(&format!("{project_key}/")) {
                let suffix = if lexical.len() == lower.len() {
                    lexical[project_key.len() + 1..].to_string()
                } else {
                    lower[project_key.len() + 1..].to_string()
                };
                mapped = Some((project_scope.clone(), suffix));
            } else if let Some(source) = source_scope {
                let source_key = raw_key(&source.root);
                if lower.starts_with(&format!("{source_key}/")) {
                    let suffix = if lexical.len() == lower.len() {
                        lexical[source_key.len() + 1..].to_string()
                    } else {
                        lower[source_key.len() + 1..].to_string()
                    };
                    mapped = Some((source.clone(), suffix));
                }
            }
        }
        let (scope, relative) = match mapped {
            Some((scope, relative)) => (Some(scope), Some(relative)),
            None => (None, None),
        };
        return Some(Diagnostic {
            raw_path,
            line,
            column,
            severity: severity.into(),
            message: message.to_string(),
            scope,
            relative,
        });
    }
    None
}
