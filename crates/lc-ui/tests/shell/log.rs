#[test]
fn a_crash_is_kept_on_disk() {
    let root = std::env::temp_dir().join(format!("zcenery-crash-{}", std::process::id()));
    super::on_crash(&root);
    std::thread::spawn(|| panic!("test crash")).join().ok();
    let _ = std::panic::take_hook();
    let text = std::fs::read_to_string(root.join("logs/crash.txt")).unwrap();
    assert!(text.contains("test crash"), "{text}");
}
