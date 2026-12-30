//! Bootstrap the profile before creating the workbench. No cwd or system-drive fallback.
use crate::workspace::{canonical, err, is_link, Result};
use serde_json::{json, Value};
use std::{
    env, fs,
    io::Write,
    path::{Path, PathBuf},
    sync::Mutex,
};
use tauri::{AppHandle, Manager, WebviewWindowBuilder};

fn test_root() -> Option<PathBuf> {
    env::var_os("SYLPH_TEST_ROOT")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
}

pub fn root() -> Result<PathBuf> {
    if let Some(path) = test_root() {
        return Ok(path);
    }
    let mut exe = env::current_exe().map_err(err)?;
    if !exe.pop() {
        return Err("无法定位 Sylph 安装目录".into());
    }
    Ok(exe)
}

pub fn directory(path: &Path, create: bool) -> Result<PathBuf> {
    if !path.is_absolute() {
        return Err("请输入绝对路径".into());
    }
    let check = || -> Result<PathBuf> {
        if create {
            fs::create_dir_all(path).map_err(err)?;
        }
        if is_link(&fs::symlink_metadata(path).map_err(err)?) {
            return Err("不能使用链接目录".into());
        }
        let dir = canonical(path)?;
        tempfile::NamedTempFile::new_in(&dir)
            .map_err(err)?
            .close()
            .map_err(err)?;
        Ok(dir)
    };
    check().map_err(|e| format!("目录不可用 · {} · {e}", path.display()))
}

pub fn atomic(path: &Path, bytes: &[u8], new: bool) -> Result<()> {
    let mut tmp = tempfile::NamedTempFile::new_in(path.parent().ok_or("无父目录")?).map_err(err)?;
    tmp.write_all(bytes).map_err(err)?;
    tmp.as_file().sync_all().map_err(err)?;
    if new {
        tmp.persist_noclobber(path)
    } else {
        tmp.persist(path)
    }
    .map_err(err)?;
    Ok(())
}

#[cfg(windows)]
fn owner() -> Option<String> {
    use winreg::{enums::HKEY_LOCAL_MACHINE, RegKey};
    let guid: String = RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey(r"SOFTWARE\Microsoft\Cryptography")
        .ok()?
        .get_value("MachineGuid")
        .ok()?;
    let identity = format!(
        "{}|{}|{}",
        guid,
        env::var("USERPROFILE").ok()?,
        root().ok()?.display()
    );
    Some(crate::files::digest(identity.as_bytes()))
}
#[cfg(not(windows))]
fn owner() -> Option<String> {
    None
}

fn validate(key: &str, value: &Value) -> Result<()> {
    let valid = match key {
        "trust" | "developerTools" => value
            .as_array()
            .is_some_and(|arr| arr.iter().all(Value::is_string)),
        "appearance" => {
            ["dark", "numbers", "wrap", "highlight"]
                .iter()
                .all(|k| value[k].is_boolean())
                && value["fontSize"]
                    .as_u64()
                    .is_some_and(|s| (11..=22).contains(&s))
        }
        "sessions" => {
            value["recent"]
                .as_array()
                .is_some_and(|arr| arr.iter().all(Value::is_string))
                && value["projects"].as_object().is_some_and(|p| {
                    p.values().all(|v| {
                        v["files"]
                            .as_array()
                            .is_some_and(|files| files.iter().all(|f| f["relative"].is_string()))
                    })
                })
        }
        "builds" => value["projects"].as_object().is_some_and(|p| {
            p.values().all(|v| {
                v["active"].is_string()
                    && v["configs"].as_array().is_some_and(|a| {
                        a.iter().all(|c| {
                            ["name", "board", "app", "env", "dir"]
                                .iter()
                                .all(|k| c[k].is_string())
                        })
                    })
            })
        }),
        "environments" => value["profiles"].as_array().is_some_and(|p| {
            p.iter().all(|v| {
                v["name"].is_string()
                    && v["input"]
                        .as_object()
                        .is_some_and(|m| m.values().all(Value::is_string))
            })
        }),
        "taskLogDirectory" | "cacheDirectory" => {
            value.is_null() || value.as_str().is_some_and(|p| Path::new(p).is_absolute())
        }
        "backgroundIndex" => value.is_boolean(),
        "debugPort" => value
            .as_u64()
            .is_some_and(|port| (1..=65535).contains(&port)),
        _ => false,
    };
    if valid {
        Ok(())
    } else {
        Err(format!("配置项 {key} 无效"))
    }
}

pub struct Settings {
    file: PathBuf,
    data: Value,
    disk: Option<Vec<u8>>,
    web_cache: Option<PathBuf>,
}

impl Settings {
    fn open(file: PathBuf) -> Result<Self> {
        let disk = match fs::symlink_metadata(&file) {
            Ok(m) if m.is_file() && !is_link(&m) => Some(fs::read(&file).map_err(err)?),
            Ok(_) => return Err("配置必须是普通文件".into()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => return Err(err(e)),
        };
        let mut data = json!({"version":1,"settings":{}});
        if let Some(bytes) = &disk {
            data = serde_json::from_slice(bytes).map_err(err)?;
            if data["version"] != 1 {
                return Err("不支持的配置版本".into());
            }
            for (key, value) in data["settings"].as_object().ok_or("缺少 settings")? {
                validate(key, value)?;
            }
            if owner().is_none_or(|id| data["owner"] != id) {
                data["settings"]["trust"] = json!([]);
            }
        }
        Ok(Self {
            file,
            data,
            disk,
            web_cache: None,
        })
    }

    fn commit(&mut self, mut data: Value) -> Result<()> {
        data["owner"] = json!(owner());
        if let Some(previous) = &self.disk {
            if fs::read(&self.file).map_err(err)? != *previous {
                return Err("配置已被外部修改，请重新启动后再保存".into());
            }
        }
        let bytes = serde_json::to_vec_pretty(&data).map_err(err)?;
        atomic(&self.file, &bytes, self.disk.is_none())?;
        self.disk = Some(bytes);
        self.data = data;
        Ok(())
    }

    pub fn update(&mut self, key: &str, value: Value) -> Result<()> {
        validate(key, &value)?;
        if self.data["settings"][key] == value && self.data["owner"] == json!(owner()) {
            return Ok(());
        }
        let mut next = self.data.clone();
        next["settings"][key] = value;
        self.commit(next)
            .map_err(|e| format!("无法保存 {} · {e}", self.file.display()))
    }

    fn initialize(&mut self, legacy: Value) -> Result<()> {
        if self.disk.is_some() {
            return Ok(());
        }
        let mut next = self.data.clone();
        for (k, v) in legacy.as_object().ok_or("旧配置格式无效")? {
            // The old profile has no machine binding. Require fresh trust before running tools.
            if k == "trust" {
                continue;
            }
            validate(k, v)?;
            next["settings"][k] = v.clone();
        }
        self.commit(next)
    }

    pub fn snapshot(&self) -> Result<Value> {
        let base = root()?;
        let log = self.data["settings"]["taskLogDirectory"].as_str();
        let warning = match log {
            Some(path) => directory(Path::new(path), false),
            None => directory(&base.join("log"), true),
        }
        .err()
        .map(|e| format!("日志{e}。请按 Ctrl+, 重新选择日志目录。"));
        Ok(
            json!({"settings":self.data["settings"],"file":self.file,"webCache":self.web_cache,
            "warning":warning,"defaultLog":base.join("log"),"defaultCache":base.join("roming")}),
        )
    }
    pub fn cache(&self) -> Result<PathBuf> {
        match self.data["settings"]["cacheDirectory"].as_str() {
            Some(p) => directory(Path::new(p), false),
            None => directory(&root()?.join("roming"), true),
        }
    }

    pub fn owns_web_cache(&self, base: &Path) -> bool {
        self.web_cache.as_deref() == Some(base)
    }
}

pub struct Store(pub Mutex<Settings>);

pub fn alert(text: &str) {
    rfd::MessageDialog::new()
        .set_title("Sylph IDE")
        .set_level(rfd::MessageLevel::Error)
        .set_description(text)
        .show();
}

fn workbench(app: &AppHandle) -> Result<()> {
    let store = app.state::<Store>();
    let mut settings = store.0.lock().map_err(err)?;
    let path = loop {
        match settings.cache().and_then(|dir| crate::cache::profile(&dir)) {
            Ok(p) => break p,
            Err(e) => {
                alert(&format!("{e}\n请选择可写的缓存目录，取消将退出。"));
                let selected = rfd::FileDialog::new()
                    .pick_folder()
                    .ok_or("未选择缓存目录")?;
                let dir = crate::cache::validate(&selected)?;
                settings.update("cacheDirectory", json!(dir))?;
            }
        }
    };
    // WebView2 can be pointed at an external profile by the process environment.
    // Never issue a clear request against it, or against the previous cache after a switch.
    if env::var_os("WEBVIEW2_USER_DATA_FOLDER").is_none() {
        settings.web_cache = path.parent().map(Path::to_owned);
    }
    drop(settings);
    WebviewWindowBuilder::from_config(app, &app.config().app.windows[0])
        .map_err(err)?
        .data_directory(path)
        .build()
        .map_err(err)?;
    Ok(())
}

pub fn migrate(app: &AppHandle, legacy: std::result::Result<Value, String>) -> Result<()> {
    let store = app.state::<Store>();
    let mut settings = store.0.lock().map_err(err)?;
    if let Err(e) = legacy.and_then(|data| settings.initialize(data)) {
        alert(&format!(
            "旧版设置导入失败 · {e}\n原有数据保留，请在设置中重新选择路径。"
        ));
        settings.initialize(json!({}))?;
    }
    drop(settings);
    workbench(app)
}

pub fn setup(app: &AppHandle) -> Result<()> {
    let base = root()?;
    let file = directory(&base.join(".sylph"), true)
        .map_err(|e| format!("{e}\n请将 Sylph 安装或解压到可写的目录。"))?
        .join("settings.json");
    let settings = Settings::open(file.clone()).map_err(|e| {
        format!(
            "无法读取 {} · {e}\n原文件已保留，请检查或恢复备份后重试。",
            file.display()
        )
    })?;
    let legacy = if let Some(root) = test_root() {
        Some(root.join("legacy"))
    } else if cfg!(debug_assertions) {
        None
    } else {
        Some(app.path().app_local_data_dir().map_err(err)?)
    };
    let import = if let Some(path) = legacy.filter(|_| settings.disk.is_none()) {
        let local = path.join("EBWebView/Default/Local Storage");
        match local.try_exists() {
            Ok(true) if local.is_dir() => Some(path),
            Ok(false) => None,
            _ => {
                return Err(format!(
                    "无法读取旧版配置 · {}。请检查目录权限后重试。",
                    local.display()
                ))
            }
        }
    } else {
        None
    };
    app.manage(Store(Mutex::new(settings)));
    if let Some(old) = import {
        WebviewWindowBuilder::new(app, "migration", tauri::WebviewUrl::default())
            .visible(false)
            .data_directory(old)
            .build()
            .map_err(|e| format!("无法读取旧版 WebView2 设置，请检查权限 · {e}"))?;
        Ok(())
    } else {
        migrate(app, Ok(json!({})))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn import_once_and_preserve_damaged_files() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("settings.json");
        let mut settings = Settings::open(path.clone()).unwrap();
        settings
            .initialize(json!({"developerTools":["outline"],"trust":["legacy"]}))
            .unwrap();
        settings
            .initialize(json!({"developerTools":["api"]}))
            .unwrap();
        assert_eq!(
            settings.data["settings"]["developerTools"],
            json!(["outline"])
        );
        assert!(settings.data["settings"]["trust"].is_null());
        let previous = fs::read(&path).unwrap();
        assert!(settings.update("backgroundIndex", json!("broken")).is_err());
        assert_eq!(previous, fs::read(&path).unwrap());
        fs::write(&path, "broken").unwrap();
        assert!(Settings::open(path.clone()).is_err());
        assert!(settings.update("backgroundIndex", json!(false)).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "broken");
    }
    #[test]
    fn trust_is_not_portable() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("settings.json");
        fs::write(&path,r#"{"version":1,"owner":"foreign","settings":{"trust":["project"],"backgroundIndex":false}}"#).unwrap();
        let settings = Settings::open(path).unwrap();
        assert_eq!(settings.data["settings"]["trust"], json!([]));
        assert_eq!(settings.data["settings"]["backgroundIndex"], false);
    }
}
