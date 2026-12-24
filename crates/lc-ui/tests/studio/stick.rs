use super::*;

#[test]
fn progress_reads_from_the_file_d186() {
    assert_eq!(fraction("50 100"), Some(0.5));
    assert_eq!(fraction("200 100"), Some(1.0));
    assert_eq!(fraction("ok"), None);
    assert_eq!(fraction("1 0"), None);
}

#[test]
fn only_writes_without_errors_with_an_image_and_the_name_typed_d186() {
    let image = std::env::temp_dir().join(format!("zcenery-ready-{}.iso", std::process::id()));
    std::fs::write(&image, b"x").unwrap();
    let disk = Disk {
        path: "/dev/sdb".into(),
        name: "USB".into(),
        bytes: 8_000_000_000,
    };
    assert!(ready(0, &image, Some(&disk), "sdb"));
    assert!(!ready(1, &image, Some(&disk), "sdb"), "errors first");
    assert!(!ready(0, &image, Some(&disk), "sda"), "the wrong name");
    assert!(!ready(0, &image, None, "sdb"), "no stick");
    assert!(
        !ready(0, Path::new("/nowhere.iso"), Some(&disk), "sdb"),
        "no image"
    );
    std::fs::remove_file(&image).ok();
}

#[test]
fn finds_the_newest_image_d186() {
    let dir = std::env::temp_dir().join(format!("zcenery-images-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("zcenery-live-amd64.iso"), b"x").unwrap();
    std::fs::write(dir.join("other.iso"), b"x").unwrap();
    std::fs::write(dir.join("zcenery-pi5-arm64.img"), b"x").unwrap();
    assert_eq!(
        newest_image(Kind::Pc, std::slice::from_ref(&dir)),
        Some(dir.join("zcenery-live-amd64.iso"))
    );
    assert_eq!(
        newest_image(Kind::Pi5, std::slice::from_ref(&dir)),
        Some(dir.join("zcenery-pi5-arm64.img"))
    );
    std::fs::remove_dir_all(&dir).ok();
}
