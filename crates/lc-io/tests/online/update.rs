use std::sync::atomic::{AtomicUsize, Ordering};

use super::*;

fn release() -> Release {
    Release {
        version: "0.2.0".into(),
        date: "2026-12-21".into(),
        notes: vec!["Updates".into()],
        files: vec![File {
            target: "linux-x86_64".into(),
            url: "https://example.org/zcenery_0.2.0_amd64.deb".into(),
            sha256: "ab".repeat(32),
            bytes: 10,
        }],
        key: String::new(),
        sig: String::new(),
    }
}

/// A new key, in a folder of its own: tests that run side by side would wipe each other's.
fn key() -> AuthorKey {
    static MADE: AtomicUsize = AtomicUsize::new(0);
    let count = MADE.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("zc-release-{}-{count}", std::process::id()));
    std::fs::remove_dir_all(&dir).ok();
    keys::make(&dir, "Zcenery releases").unwrap()
}

#[test]
fn newer_counts_numbers_not_letters_scrum26() {
    assert!(newer("0.10.0", "0.9.3"));
    assert!(newer("v1.0.0", "0.9.9"));
    assert!(!newer("0.1.0", "0.1.0"));
    assert!(!newer("0.1.0", "0.2.0"));
}

#[test]
fn only_a_signed_list_with_this_computer_offers_an_update_scrum26() {
    let key = key();
    let trusted = key.public();
    let mut list = release();
    list.sign(&key);
    let text = serde_json::to_string(&list).unwrap();
    let found = judge(&text, "0.1.0", "linux-x86_64", &[&trusted]).unwrap();
    assert_eq!(found, Found::Newer(list.clone()));
    assert_eq!(
        judge(&text, "0.1.0", "windows-x86_64", &[&trusted]).unwrap(),
        Found::UpToDate
    );
    assert_eq!(
        judge(&text, "0.2.0", "linux-x86_64", &[&trusted]).unwrap(),
        Found::UpToDate
    );
    assert_eq!(
        judge(&text, "0.1.0", "linux-x86_64", &[]).unwrap(),
        Found::NotSetUp
    );

    // A changed address after signing is refused, and so is another key.
    let mut changed = list.clone();
    changed.files[0].url = "https://evil.example/x.deb".into();
    let changed = serde_json::to_string(&changed).unwrap();
    assert!(judge(&changed, "0.1.0", "linux-x86_64", &[&trusted]).is_err());
    assert!(judge(&text, "0.1.0", "linux-x86_64", &[&"00".repeat(32)]).is_err());
}

#[test]
fn a_release_list_is_signed_and_names_each_installer_scrum26() {
    let key = key();
    let dir = std::env::temp_dir().join(format!("zc-rel-files-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let deb = dir.join("zcenery_0.2.0_amd64.deb");
    std::fs::write(&deb, b"abc").unwrap();
    let list = release_list(
        &key,
        "0.2.0",
        "2026-12-21",
        &["New".into()],
        "https://example.org/v0.2.0/",
        &[("linux-x86_64".into(), deb)],
    )
    .unwrap();
    assert!(list.signed_by(&[&key.public()]));
    assert_eq!(
        list.files[0].url,
        "https://example.org/v0.2.0/zcenery_0.2.0_amd64.deb"
    );
    assert_eq!(list.files[0].bytes, 3);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn a_download_is_hashed_while_it_is_copied_scrum26() {
    let mut out = vec![];
    let mut seen = 0;
    let hash = copy_hashing(&mut &b"abc"[..], &mut out, &mut |n| seen = n).unwrap();
    assert_eq!(
        hash,
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!((out.as_slice(), seen), (&b"abc"[..], 3));
}
