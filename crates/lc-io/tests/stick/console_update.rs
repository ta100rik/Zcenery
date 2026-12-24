use super::*;

/// A signed update in `dir` with an app and one wing file; the trusted key.
fn make(dir: &Path, version: &str, app: &[u8]) -> String {
    let keys_dir = dir.join("key");
    let key = keys::mine(&keys_dir).unwrap_or_else(|| keys::make(&keys_dir, "Test").unwrap());
    let out = dir.join(FOLDER);
    std::fs::create_dir_all(&out).unwrap();
    std::fs::write(out.join("zcenery"), app).unwrap();
    std::fs::write(out.join("fader-module.bin"), b"wing").unwrap();
    let mut list = crate::online::update::release_list(
        &key,
        version,
        "2026-12-20",
        &[],
        ".",
        &[
            (target(), out.join("zcenery")),
            ("wing-fader-module".into(), out.join("fader-module.bin")),
        ],
    )
    .unwrap();
    for file in &mut list.files {
        file.url = file.url.trim_start_matches("./").to_owned();
    }
    list.sign(&key);
    std::fs::write(out.join(LIST), serde_json::to_string(&list).unwrap()).unwrap();
    key.public()
}

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("zcenery-cu-{name}-{}", std::process::id()));
    std::fs::remove_dir_all(&dir).ok();
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn installs_a_signed_update_and_keeps_the_good_one_before() {
    let dir = temp("install");
    let public = make(&dir, "b1", b"app one");
    let system = dir.join("system");
    let offer = read(&dir.join(FOLDER), &[public.as_str()]).unwrap();
    install(&offer, &system).unwrap();
    assert_eq!(state(&system).as_deref(), Some("trial 0"));
    assert_eq!(installed(&system).as_deref(), Some("b1"));
    assert_eq!(
        std::fs::read(system.join("app/wing/fader-module.bin")).unwrap(),
        b"wing"
    );
    // It ran a minute; the next update keeps it as the way back.
    std::fs::write(system.join("state"), "good\n").unwrap();
    let public = make(&dir, "b2", b"app two");
    let offer = read(&dir.join(FOLDER), &[public.as_str()]).unwrap();
    install(&offer, &system).unwrap();
    assert_eq!(installed(&system).as_deref(), Some("b2"));
    assert_eq!(
        std::fs::read(system.join("previous/zcenery")).unwrap(),
        b"app one"
    );
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn refuses_unsigned_changed_or_untrusted_updates() {
    let dir = temp("refuse");
    let public = make(&dir, "b1", b"app");
    let folder = dir.join(FOLDER);
    assert!(read(&folder, &[]).is_err(), "no release key: not set up");
    assert!(
        read(&folder, &["00".repeat(32).as_str()]).is_err(),
        "another key"
    );
    // A changed app: the list is still signed, the file isn't the one in it.
    std::fs::write(folder.join("zcenery"), b"evil").unwrap();
    let offer = read(&folder, &[public.as_str()]).unwrap();
    let system = dir.join("system");
    assert!(install(&offer, &system).is_err());
    assert!(installed(&system).is_none(), "nothing installed");
    // A changed list.
    let text = std::fs::read_to_string(folder.join(LIST)).unwrap();
    std::fs::write(folder.join(LIST), text.replace("b1", "b9")).unwrap();
    assert!(read(&folder, &[public.as_str()]).is_err());
    std::fs::remove_dir_all(&dir).ok();
}
