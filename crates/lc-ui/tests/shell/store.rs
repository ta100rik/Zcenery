use super::*;

#[test]
fn settings_round_trip() {
    let dir = std::env::temp_dir().join(format!("zcenery-test-settings-{}", std::process::id()));
    std::fs::remove_dir_all(&dir).ok();
    let store = Store::with(lc_store::FileStore::at(dir));
    assert_eq!(store.settings(), Settings::default());
    let x = Settings {
        screens: Some(1),
        ..Settings::default()
    };
    store.save_settings(&x);
    assert_eq!(store.settings().screens, Some(1));
}
