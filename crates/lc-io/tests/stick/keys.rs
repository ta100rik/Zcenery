use super::*;

fn folder(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("zcenery-keys-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

/// Light Argon2 for tests; real backups use 64 MiB.
const LIGHT: (u32, u32) = (64, 1);

#[test]
fn an_author_signs_and_anyone_can_check_d175() {
    let data = folder("sign");
    let key = make(&data, "  Lisa ").unwrap();
    assert_eq!(key.name, "Lisa");
    let signature = key.sign(b"show v1");
    assert!(check(&key.public(), b"show v1", &signature));
    assert!(
        !check(&key.public(), b"show v2", &signature),
        "a changed show fails"
    );
    let other = make(&folder("other"), "Sam").unwrap();
    assert!(
        !check(&other.public(), b"show v1", &signature),
        "someone else's key fails"
    );
    assert!(!check("zz", b"show v1", &signature));
    let again = mine(&data).unwrap();
    assert_eq!(again.public(), key.public());
    assert!(make(&data, "Lisa").is_err(), "a key is never replaced");
    assert!(!format!("{key:?}").contains(&hex(&key.secret.to_bytes())));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(data.join(FILE))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600);
    }
    let _ = std::fs::remove_dir_all(&data);
}

#[test]
fn the_backup_needs_the_pin_and_brings_the_same_key_d175() {
    let key = make(&folder("from"), "Lisa").unwrap();
    assert!(key.backup("123").is_err(), "too short");
    assert!(key.backup("12345a").is_err(), "digits only");
    let backup = key.backup_with("482913", LIGHT.0, LIGHT.1).unwrap();
    assert!(
        !backup.contains(&hex(&key.secret.to_bytes())),
        "never in the clear"
    );
    let to = folder("to");
    assert_eq!(restore(&to, &backup, "000000").unwrap_err(), "wrong PIN");
    assert!(mine(&to).is_none());
    let back = restore(&to, &backup, "482913").unwrap();
    assert_eq!(back.public(), key.public());
    assert_eq!(back.name, "Lisa");
    assert!(check(&key.public(), b"x", &back.sign(b"x")));
    // Restoring the same key again is fine; another key is not.
    assert!(restore(&to, &backup, "482913").is_ok());
    let other = make(&folder("third"), "Sam").unwrap();
    let other = other.backup_with("111111", LIGHT.0, LIGHT.1).unwrap();
    assert!(restore(&to, &other, "111111").is_err());
    assert!(restore(&to, "not a backup", "482913").is_err());
    let greedy = backup.replace(&format!("\"m\": {}", LIGHT.0), "\"m\": 4000000000");
    assert!(restore(&folder("greedy"), &greedy, "482913").is_err());
}
