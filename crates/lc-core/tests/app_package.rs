use super::*;

#[test]
fn a_program_next_to_a_package_manifest_is_an_msix() {
    let folder = std::env::temp_dir().join(format!("zcenery-msix-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let program = folder.join("zcenery-studio.exe");
    assert!(!has_manifest(&program));
    std::fs::write(folder.join(MANIFEST), "").unwrap();
    assert!(has_manifest(&program));
    std::fs::remove_dir_all(&folder).ok();
}
