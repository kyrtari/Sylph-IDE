use crate::{
    environment, files, search,
    workspace::{mutate, Scope, Workspace},
};
use std::{fs, path::Path, sync::atomic::Ordering};
use tempfile::{tempdir, TempDir};

fn setup() -> (TempDir, Workspace, Scope) {
    let temp = tempdir().unwrap();
    let root = temp.path().join("项目 A");
    fs::create_dir(&root).unwrap();
    let ws = Workspace::default();
    let scope = ws.activate(root.to_str().unwrap(), false).unwrap().unwrap();
    (temp, ws, scope)
}

#[test]
fn save_preserves_encoding_and_rejects_stale_writes() {
    let (_temp, ws, root) = setup();
    let path = Path::new(&root.root).join("源 文件.c");
    for bom in [false, true] {
        for eol in ["\n", "\r\n"] {
            let prefix = if bom { "\u{FEFF}" } else { "" };
            fs::write(&path, format!("{prefix}中文{eol}x")).unwrap();
            let old = files::read(&path).unwrap();
            assert_eq!(old.bom, bom);
            assert_eq!(old.text, format!("中文{eol}x"));
            let new = old.text.replace("x", "y");
            files::save(&ws, &root, "源 文件.c", &old.version, &new, bom).unwrap();
            assert_eq!(
                fs::read_to_string(&path).unwrap(),
                format!("{prefix}中文{eol}y")
            );
            assert!(files::save(&ws, &root, "源 文件.c", &old.version, "bad", bom).is_err());
            assert!(files::save(&ws, &root, "源 文件.c", "", "bad", bom).is_err());
            assert_eq!(
                fs::read_to_string(&path).unwrap(),
                format!("{prefix}中文{eol}y")
            );
        }
    }
}
#[test]
fn reject_bad_encoding_and_binary() {
    let (_temp, ws, root) = setup();
    let p = Path::new(&root.root).join("data");
    for bytes in [&b"A\r\nB\n"[..], b"Z\xff", b"one\0two"] {
        fs::write(&p, bytes).unwrap();
        let doc = files::read(&p).unwrap();
        assert!(doc.readonly.is_some());
        assert!(files::save(&ws, &root, "data", &doc.version, "overwritten", false).is_err());
        assert_eq!(fs::read(&p).unwrap(), bytes);
    }
}

#[test]
fn file_actions_and_scope() {
    let (temp, ws, root) = setup();
    for name in [
        "..",
        "../file",
        "/bad",
        r"..\outside",
        r"C:\file",
        "x:stream",
        "CON",
        "file.",
        "NUL.c",
    ] {
        assert!(ws.destination(&root, name).is_err(), "{name}");
    }
    mutate(&ws, &root, "folder", "src", "").unwrap();
    mutate(&ws, &root, "file", "src/main.c", "").unwrap();
    mutate(&ws, &root, "rename", "src/main.c", "src/test.c").unwrap();
    assert!(mutate(&ws, &root, "delete", "src", "").is_err());
    assert!(mutate(&ws, &root, "delete", "", "").is_err());
    mutate(&ws, &root, "delete", "src/test.c", "").unwrap();
    mutate(&ws, &root, "delete", "src", "").unwrap();
    ws.activate(temp.path().to_str().unwrap(), false).unwrap();
    assert!(mutate(&ws, &root, "file", "obsolete", "").is_err());
}

#[test]
fn source_readonly_search_and_cancel() {
    let (_temp, ws, root) = setup();
    let src = Path::new(&root.root).join("zephyr");
    fs::create_dir_all(src.join("include/zephyr")).unwrap();
    fs::write(src.join("VERSION"), "VERSION_MAJOR = 4").unwrap();
    fs::write(src.join("include/zephyr/kernel.h"), "//\nvoid k_sleep();").unwrap();
    let scope = ws.activate(src.to_str().unwrap(), true).unwrap().unwrap();
    assert!(mutate(&ws, &scope, "file", "new.c", "").is_err());
    assert!(mutate(&ws, &root, "delete", "zephyr/VERSION", "").is_err());
    assert!(mutate(&ws, &root, "file", "zephyr/new.c", "").is_err());
    let ticket = ws.search.load(Ordering::Relaxed);
    let matches = search::search(&ws, &scope, ticket, "K_SLEEP", false, &[], |_| {}).unwrap();
    assert_eq!(matches.hits[0].line, 2);
    assert_eq!(matches.hits[0].path, "include/zephyr/kernel.h");
    assert!(search::search(&ws, &scope, ticket - 1, "kernel", true, &[], |_| {}).is_err());
    ws.activate("", true).unwrap();
    assert!(ws.resolve(&scope, "VERSION", false).is_err());
}
#[test]
fn manual_tools_never_fall_back_to_path() {
    let temp = tempdir().unwrap();
    let root = temp.path();
    fs::create_dir(root.join("bin")).unwrap();
    fs::write(root.join("bin/cmake.exe"), "").unwrap();
    fs::create_dir_all(root.join("sdk-a/cmake")).unwrap();
    fs::write(root.join("sdk-a/sdk_version"), "1.0").unwrap();
    let path = root.display().to_string();
    let result = environment::validate(
        [
            ("cmake".into(), path.clone()),
            ("sdk".into(), path.clone()),
            ("ninja".into(), path),
        ]
        .into(),
    );
    assert!(result["cmake"].path.is_some());
    assert!(result["ninja"].path.is_none());
    assert_eq!(result["sdk"].candidates.len(), 1);
}

#[test]
fn write_protection_and_failed_switch_keep_original() {
    let (temp, ws, scope) = setup();
    let path = Path::new(&scope.root).join("readonly.h");
    fs::write(&path, "first").unwrap();
    let initial = files::read(&path).unwrap();
    let original = fs::metadata(&path).unwrap().permissions();
    let mut permissions = original.clone();
    permissions.set_readonly(true);
    fs::set_permissions(&path, permissions).unwrap();
    assert!(files::read(&path).unwrap().readonly.is_some());
    assert!(files::save(&ws, &scope, "readonly.h", &initial.version, "new", false).is_err());
    fs::set_permissions(&path, original).unwrap();
    assert!(ws
        .activate(temp.path().join("missing").to_str().unwrap(), false)
        .is_err());
    assert_eq!(
        fs::read(ws.resolve(&scope, "readonly.h", false).unwrap()).unwrap(),
        b"first"
    );
}

#[test]
fn search_limit_exclusions_and_name_mode() {
    let (_tmp, ws, scope) = setup();
    let root = Path::new(&scope.root);
    fs::create_dir(root.join("build")).unwrap();
    fs::write(root.join("build/cache.c"), "test").unwrap();
    fs::write(root.join("main.c"), "test\n".repeat(410)).unwrap();
    let ticket = ws.search.load(Ordering::SeqCst);
    let by_name = search::search(&ws, &scope, ticket, ".C", true, &[], |_| {}).unwrap();
    assert_eq!(by_name.hits.len(), 1);
    let all = search::search(&ws, &scope, ticket, "test", false, &[], |_| {}).unwrap();
    assert_eq!(all.hits.len(), 300);
    assert!(all.truncated);
    let excluded = search::search(
        &ws,
        &scope,
        ticket,
        "test",
        false,
        &["main.c".into()],
        |_| {},
    )
    .unwrap();
    assert!(excluded.hits.is_empty());
}
