//! Single-use build-to-flash handoff. Nothing in this module authorizes an old build.
use crate::{
    build::{self, BuildConfig, ImageStats, ResolvedBuild},
    environment::{self, EnvSnapshot},
    workspace::{err, Result},
};
use notify::{EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File, OpenOptions},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
};

pub struct Changes {
    _watcher: RecommendedWatcher,
    dirty: Arc<AtomicBool>,
}

impl Changes {
    pub fn start(
        build: &ResolvedBuild,
        env: &EnvSnapshot,
        logs: crate::task_logs::TaskLogs,
    ) -> Result<Self> {
        let dirty = Arc::new(AtomicBool::new(false));
        let flag = dirty.clone();
        let output = build.build_dir.clone();
        let mut watcher =
            notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
                let changed = match event {
                    Err(_) => true,
                    Ok(e) if e.need_rescan() => true,
                    Ok(e) if matches!(e.kind, EventKind::Access(_)) => false,
                    Ok(e) => {
                        e.paths.is_empty()
                            || e.paths.iter().any(|p| {
                                if logs.is_log_event(p, e.kind)
                                    || p.starts_with(&output)
                                    || output.starts_with(p)
                                {
                                    return false;
                                }
                                !p.components().any(|c| {
                                    matches!(
                                        c.as_os_str().to_str(),
                                        Some(".git" | ".cache" | "__pycache__" | ".venv")
                                    )
                                })
                            })
                    }
                };
                if changed {
                    flag.store(true, Ordering::SeqCst);
                }
            })
            .map_err(err)?;
        watcher
            .watch(&build.project_root, RecursiveMode::Recursive)
            .map_err(err)?;
        if let Some(src) = env.paths.get("source") {
            if !Path::new(src).starts_with(&build.project_root) {
                watcher
                    .watch(Path::new(src), RecursiveMode::Recursive)
                    .map_err(err)?;
            }
        }
        Ok(Self {
            _watcher: watcher,
            dirty,
        })
    }
    pub fn check(&self) -> Result<()> {
        if self.dirty.load(Ordering::SeqCst) {
            Err("检测到构建期间工程或 Zephyr 源码变化，已阻止烧录，请重新构建".into())
        } else {
            Ok(())
        }
    }
}

fn digest(path: &Path) -> Result<[u8; 32]> {
    if !build::regular(path) {
        return Err(format!("文件缺失或为链接：{}", path.display()));
    }
    Ok(Sha256::digest(fs::read(path).map_err(err)?).into())
}

fn runner_options(text: &str) -> Result<()> {
    // Only support the SWD profile whose selected file is the verified HEX.
    let mut lines = text
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.starts_with('#'));
    if !lines.any(|s| s == "args:") || !lines.any(|s| s == "stm32cubeprogrammer:") {
        return Err("缺少 STM32CubeProgrammer 参数".into());
    }
    let options: Vec<_> = lines.take_while(|s| !s.ends_with(':')).collect();
    if !options.contains(&"- --port=swd")
        || options.iter().any(|s| {
            !matches!(
                *s,
                "- --port=swd" | "- --reset-mode=hw" | "- --reset-mode=sw"
            )
        })
    {
        return Err("仅支持 STM32CubeProgrammer 标准 SWD 配置，拒绝未知下载选项".into());
    }
    Ok(())
}

#[derive(PartialEq)]
struct Proof {
    config: BuildConfig,
    root: PathBuf,
    snapshot: String,
    elf: String,
    hex: String,
    cache: [u8; 32],
    kconfig: [u8; 32],
    runners: [u8; 32],
    programmer: [u8; 32],
    west: [u8; 32],
}

impl Proof {
    fn capture(
        build: &ResolvedBuild,
        cfg: &BuildConfig,
        env: &EnvSnapshot,
        image: &ImageStats,
    ) -> Result<Self> {
        if !env.flash_ok || !environment::programmer_current(env) {
            return Err("请核对 west 和手选的 STM32CubeProgrammer".into());
        }
        if image.runner.as_deref() != Some("stm32cubeprogrammer")
            || !image.notes.is_empty()
            || image.flash_bytes.is_none()
            || (!cfg.runner.is_empty() && !cfg.runner.eq_ignore_ascii_case("stm32cubeprogrammer"))
        {
            return Err("镜像或 runner 未通过核验".into());
        }
        let runners = build.build_dir.join("zephyr/runners.yaml");
        runner_options(&fs::read_to_string(&runners).map_err(err)?)?;
        Ok(Self {
            root: build.project_root.clone(),
            config: cfg.clone(),
            snapshot: env.id.clone(),
            elf: image.elf.as_ref().ok_or("ELF 缺失")?.sha256.clone(),
            hex: image.hex.as_ref().ok_or("HEX 缺失")?.sha256.clone(),
            cache: digest(&build.build_dir.join("CMakeCache.txt"))?,
            kconfig: digest(&build.build_dir.join("zephyr/.config"))?,
            runners: digest(&runners)?,
            programmer: digest(Path::new(environment::exe(env, "programmer")?))?,
            west: digest(Path::new(environment::exe(env, "west")?))?,
        })
    }
}

pub struct Pending {
    changes: Changes,
    proof: Proof,
}
pub struct Verified {
    changes: Changes,
    _files: Vec<File>,
    pub args: Vec<String>,
    pub image: ImageStats,
}

impl Pending {
    pub fn stage(
        changes: Changes,
        build: &ResolvedBuild,
        cfg: &BuildConfig,
        env: &EnvSnapshot,
        image: &ImageStats,
    ) -> Result<Self> {
        changes.check()?;
        Ok(Self {
            changes,
            proof: Proof::capture(build, cfg, env, image)?,
        })
    }

    pub fn consume(
        self,
        build: &ResolvedBuild,
        cfg: &BuildConfig,
        env: &EnvSnapshot,
    ) -> Result<Verified> {
        self.changes.check()?;
        if !build.cache.clean_allowed || !build.cache.ok {
            return Err("目录或缓存已失效".into());
        }
        if build.build_dir.join("domains.yaml").exists()
            || build.build_dir.join("zephyr/runners.yaml").is_symlink()
        {
            return Err("不支持多镜像或链接的 runner 配置".into());
        }
        let mut files = Vec::new();
        for relative in [
            "CMakeCache.txt",
            "zephyr/.config",
            "zephyr/runners.yaml",
            "zephyr/zephyr.elf",
            "zephyr/zephyr.hex",
        ] {
            let path = build.build_dir.join(relative);
            if !build::regular(&path) {
                return Err("待烧录文件已变化".into());
            }
            let mut options = OpenOptions::new();
            options.read(true);
            #[cfg(windows)]
            {
                use std::os::windows::fs::OpenOptionsExt;
                options.share_mode(1); // FILE_SHARE_READ, held until west exits
            }
            files.push(options.open(path).map_err(err)?);
        }
        let image = build::inspect_image(&build.build_dir);
        if self.proof != Proof::capture(build, cfg, env, &image)? {
            return Err("镜像、缓存、工具或配置已改变，请重新构建".into());
        }
        let args = vec![
            "flash".into(),
            "--no-rebuild".into(),
            "-d".into(),
            build.dir_rel.clone(),
            "-r".into(),
            "stm32cubeprogrammer".into(),
            "--".into(),
            "--cli".into(),
            environment::exe(env, "programmer")?.to_owned(),
        ];
        Ok(Verified {
            changes: self.changes,
            _files: files,
            args,
            image,
        })
    }
}
impl Verified {
    pub fn check(&self) -> Result<()> {
        self.changes.check()
    }
}

#[test]
fn only_swd_default_hex_is_supported() {
    let swd = "args:\n  stm32cubeprogrammer:\n    - --port=swd\n    - --reset-mode=hw";
    assert!(runner_options(swd).is_ok());
    for option in ["--use-elf", "--download-address=0", "--port=usb1"] {
        assert!(runner_options(&format!("{swd}\n    # comment\n\n    - {option}")).is_err());
    }
}
