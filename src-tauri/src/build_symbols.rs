//! Read-only completion data from a validated build. Never evaluate CMake or Kconfig.
use crate::{
    build::ResolvedBuild,
    environment::EnvSnapshot,
    workspace::{err, is_link, Result, Scope, Workspace},
};
use serde_json::{json, Value};
use std::{collections::BTreeMap, fs, io::Read, path::Path};

fn identifier(text: &str) -> bool {
    !text.is_empty()
        && text.len() <= 160
        && text.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

fn read(path: &Path, limit: u64) -> Option<String> {
    let meta = fs::symlink_metadata(path).ok()?;
    if !meta.is_file() || is_link(&meta) || meta.len() > limit {
        return None;
    }
    let mut text = String::new();
    fs::File::open(path)
        .ok()?
        .take(limit + 1)
        .read_to_string(&mut text)
        .ok()?;
    (text.len() as u64 <= limit).then_some(text)
}

fn cache_names(text: &str) -> Vec<&str> {
    text.lines()
        .filter_map(|line| {
            let (name, value) = line.split_once(':')?;
            let (kind, _) = value.split_once('=')?;
            (identifier(name) && !matches!(kind, "INTERNAL" | "STATIC")).then_some(name)
        })
        .take(4096)
        .collect()
}

pub fn cache(build: &ResolvedBuild) -> Value {
    let text = read(&build.build_dir.join("CMakeCache.txt"), 8 << 20).unwrap_or_default();
    // Values can include credentials and machine-specific paths.
    json!(cache_names(&text))
}

type Symbols = BTreeMap<String, (String, String)>;

fn definitions(text: &str, out: &mut Symbols) {
    let mut symbol = None;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut words = line.split_whitespace();
        let Some(first) = words.next() else { continue };
        match first {
            "config" | "menuconfig" => symbol = words.next().filter(|name| identifier(name)),
            "bool" | "int" | "hex" | "string" | "tristate" | "def_bool" | "def_tristate" => {
                let Some(name) = symbol.take() else { continue };
                let kind = first.trim_start_matches("def_");
                let prompt = line[first.len()..]
                    .trim_start()
                    .strip_prefix('"')
                    .and_then(|text| text.split_once('"'))
                    .map(|(p, _)| p)
                    .unwrap_or("");
                if out.len() >= 24000 {
                    break;
                }
                if !prompt.is_empty() || !out.contains_key(name) {
                    out.insert(
                        name.to_string(),
                        (kind.into(), prompt.chars().take(128).collect()),
                    );
                }
            }
            "depends" | "prompt" | "default" => {}
            _ => symbol = None,
        }
    }
}

fn relative(path: &Path, scope: &Scope) -> Option<String> {
    let rel = path.strip_prefix(&scope.root).ok()?;
    let name = rel.file_name()?.to_str()?;
    if name != "Kconfig" && !name.starts_with("Kconfig.") {
        return None;
    }
    Some(rel.to_str()?.replace('\\', "/"))
}

// Use only the build's input manifest. Skip modules outside the two active roots,
// links, generated build files and invalid entries. No recursive SDK scan.
pub fn kconfig(ws: &Workspace, build: &ResolvedBuild, env: &EnvSnapshot) -> Result<Value> {
    let project = ws.active_project()?;
    if Path::new(&project.root) != build.project_root || !ws.is_trusted(&project) {
        return Err("当前工程已切换或未信任".into());
    }
    let manifest = format!(
        "{}/zephyr/kconfig/sources.txt",
        build.dir_rel.replace('\\', "/")
    );
    let path = ws.resolve(&project, &manifest, false)?;
    let entries = read(&path, 2 << 20).ok_or("无法读取 Kconfig 输入清单")?;
    let source = env.paths.get("source").map(|root| Scope {
        root: root.clone(),
        source: true,
    });
    let mut out = Symbols::new();
    let mut remaining = 24u64 << 20;
    for entry in entries.lines().take(8192) {
        let path = Path::new(entry);
        if path.starts_with(&build.build_dir) {
            continue;
        }
        if remaining == 0 || !ws.is_trusted(&project) || out.len() >= 24000 {
            break;
        }
        for scope in std::iter::once(&project).chain(source.iter()) {
            let Some(rel) = relative(path, scope) else {
                continue;
            };
            let Ok(file) = ws.resolve(scope, &rel, false) else {
                continue;
            };
            if let Some(text) = read(&file, remaining.min(512 << 10)) {
                remaining -= text.len() as u64;
                definitions(&text, &mut out);
            }
            break;
        }
    }
    if !ws.is_trusted(&project) {
        return Err("工程已切换或已撤销信任".into());
    }
    serde_json::to_value(out).map_err(err)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_only_reads_kconfig_inside_the_active_roots() {
        let dir = tempfile::tempdir().unwrap();
        let ws = Workspace::default();
        let scope = ws
            .activate(dir.path().to_str().unwrap(), false)
            .unwrap()
            .unwrap();
        let root = Path::new(&scope.root);
        let dest = root.join("build/zephyr/kconfig");
        fs::create_dir_all(&dest).unwrap();
        let external = tempfile::tempdir().unwrap();
        let files = [
            (root.join("Kconfig.app"), "APP"),
            (root.join("not_kconfig"), "IGNORE"),
            (external.path().join("Kconfig"), "OUTSIDE"),
            (root.join("build/Kconfig.dts"), "GENERATED"),
        ];
        let mut list = String::new();
        for (path, name) in files {
            fs::write(&path, format!("config {name}\n bool \"Test\"\n")).unwrap();
            list.push_str(&format!("{}\n", path.display()));
        }
        fs::write(dest.join("sources.txt"), list).unwrap();
        let build = ResolvedBuild {
            project_root: root.to_owned(),
            build_dir: root.join("build"),
            dir_rel: "build".into(),
            app_rel: ".".into(),
            cache: Default::default(),
            params: Default::default(),
        };
        let env = EnvSnapshot::default();
        assert!(kconfig(&ws, &build, &env).is_err());
        ws.set_trusted(&scope.root, true).unwrap();
        assert_eq!(
            kconfig(&ws, &build, &env).unwrap(),
            json!({"APP":["bool","Test"]})
        );
    }

    #[test]
    fn only_normal_cache_variable_names_are_exposed() {
        let raw = "// doc\nBOARD:STRING=test\n_TOKEN:UNINITIALIZED=private\nX:INTERNAL=a\nNAME-ADVANCED:INTERNAL=1\n# ignored:FILEPATH=x";
        assert_eq!(cache_names(raw), ["BOARD", "_TOKEN"]);
    }

    #[test]
    fn reads_symbol_types_and_prompts_without_evaluating_sources() {
        let mut out = Symbols::new();
        definitions("config APP_COUNT\n int \"Count\" if APP\nmenuconfig APP\n bool \"Feature\"\nconfig BAD-NAME\n bool\nconfig FLAG\n def_bool y\n", &mut out);
        assert_eq!(out.len(), 3);
        assert_eq!(out["APP_COUNT"], ("int".into(), "Count".into()));
        assert_eq!(out["APP"].1, "Feature");
        assert_eq!(out["FLAG"].0, "bool");
    }
}
