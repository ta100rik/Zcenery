use super::*;

#[test]
fn reads_the_image_line_of_sha256sums() {
    let a = "ab".repeat(32);
    let b = "CD".repeat(32);
    let sums = format!("{a}  zcenery-studio-setup.exe\n{b} *zcenery-live-amd64.iso\nnot a line\n");
    assert_eq!(sum_for(&sums, IMAGE), Some("cd".repeat(32)));
    assert_eq!(sum_for(&sums, "start-zcenery.command"), None);
    assert_eq!(sum_for("short  zcenery-live-amd64.iso", IMAGE), None);
}

#[test]
fn keeps_a_checked_image_until_a_newer_one_is_out() {
    let dir = std::env::temp_dir().join(format!("zcenery-live-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let sha = "ef".repeat(32);
    assert_eq!(cached(&dir, Kind::Pc, &sha), None);
    std::fs::write(dir.join(IMAGE), b"image").unwrap();
    // Not checked yet: no kept hash.
    assert_eq!(cached(&dir, Kind::Pc, &sha), None);
    std::fs::write(dir.join(format!("{IMAGE}.sha256")), &sha).unwrap();
    assert_eq!(cached(&dir, Kind::Pc, &sha), Some(dir.join(IMAGE)));
    assert_eq!(cached(&dir, Kind::Pc, &"01".repeat(32)), None);
    // The Pi image is kept apart: the computer's hash says nothing about it.
    assert_eq!(cached(&dir, Kind::Pi5, &sha), None);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn the_pi_image_is_unpacked_after_the_check() {
    use std::io::Write;
    let dir = std::env::temp_dir().join(format!("zcenery-pi-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let packed = dir.join(Kind::Pi5.asset());
    let mut gz = flate2::write::GzEncoder::new(
        std::fs::File::create(&packed).unwrap(),
        flate2::Compression::fast(),
    );
    gz.write_all(&[7u8; 100_000]).unwrap();
    gz.finish().unwrap();
    let image = dir.join(Kind::Pi5.image());
    unpack(&packed, &image).unwrap();
    assert_eq!(std::fs::read(&image).unwrap(), vec![7u8; 100_000]);
    // Not a gzip file: an error, and no half image left behind.
    std::fs::write(&packed, b"not gzip").unwrap();
    std::fs::remove_file(&image).unwrap();
    assert!(unpack(&packed, &image).is_err());
    assert!(!image.exists());
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn each_kind_has_its_own_file_in_the_release() {
    let sums = format!(
        "{}  zcenery-live-amd64.iso\n{}  zcenery-live-pi5-arm64.img.gz\n",
        "aa".repeat(32),
        "bb".repeat(32)
    );
    assert_eq!(sum_for(&sums, Kind::Pc.asset()), Some("aa".repeat(32)));
    assert_eq!(sum_for(&sums, Kind::Pi5.asset()), Some("bb".repeat(32)));
}
