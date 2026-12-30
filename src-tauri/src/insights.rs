use crate::{
    build::{self, BuildConfig, ResolvedBuild},
    environment::{self, EnvSnapshot},
    workspace::{err, Result, Scope, Workspace},
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{collections::BTreeMap, fs, path::Path};

#[derive(Deserialize, serde::Serialize)]
pub struct Context {
    pub project: Scope,
    config: BuildConfig,
    input: BTreeMap<String, String>,
}

impl Context {
    pub fn resolve(self, ws: &Workspace) -> Result<(ResolvedBuild, EnvSnapshot)> {
        if !ws.is_trusted(&self.project) {
            return Err("请先信任当前工程".into());
        }
        let snapshot = environment::inspection(self.input);
        for key in [
            "workspace",
            "source",
            "sdk",
            "venv",
            "python",
            "cmake",
            "ninja",
        ] {
            if let Some(check) = snapshot.checks.get(key).filter(|c| {
                c.path.is_none()
                    && snapshot
                        .inputs
                        .get(key)
                        .is_some_and(|s| !s.trim().is_empty())
            }) {
                return Err(format!("{key} · {}", check.message));
            }
        }
        let resolved = build::prepare(Path::new(&self.project.root), &self.config, &snapshot)?;
        if !resolved.cache.ok {
            return Err(resolved.cache.messages.join(" · "));
        }
        if resolved.cache.cache_path.is_none() {
            return Err("请先构建当前配置".into());
        }
        Ok((resolved, snapshot))
    }
}

pub fn read(ws: &Workspace, context: Context, tool: &str) -> Result<Value> {
    let (build, env) = context.resolve(ws)?;
    let file = match tool {
        "cmakeVariables" => return Ok(crate::build_symbols::cache(&build)),
        "kconfigDefinitions" => return crate::build_symbols::kconfig(ws, &build, &env),
        "kconfig" => ".config",
        "devicetree" => "zephyr.dts",
        "resources" => {
            let stats = build::inspect_image(&build.build_dir);
            return Ok(json!(stats));
        }
        _ => return Err("未知构建工具".into()),
    };
    let path = build.build_dir.join("zephyr").join(file);
    if !build::regular(&path) || fs::metadata(&path).map_err(err)?.len() > 8 * 1024 * 1024 {
        return Err(format!("{file} 不存在、不是普通文件或超过 8 MiB"));
    }
    Ok(Value::String(fs::read_to_string(path).map_err(err)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn untrusted_and_unknown_contexts_cannot_inspect_builds() {
        let root = tempfile::tempdir().unwrap();
        let ws = Workspace::default();
        let scope = ws
            .activate(root.path().to_str().unwrap(), false)
            .unwrap()
            .unwrap();
        let context = || Context {
            project: scope.clone(),
            config: BuildConfig {
                name: "Debug".into(),
                app: ".".into(),
                dir: "build".into(),
                board: "board".into(),
                ..Default::default()
            },
            input: BTreeMap::new(),
        };
        assert!(read(&ws, context(), "kconfig")
            .unwrap_err()
            .contains("信任"));
        ws.set_trusted(&scope.root, true).unwrap();
        assert!(read(&ws, context(), "resources")
            .unwrap_err()
            .contains("先构建"));
        ws.activate("", false).unwrap();
        assert!(read(&ws, context(), "devicetree").is_err());
    }
}
