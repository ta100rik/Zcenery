use super::*;

#[test]
fn reads_what_zcenery_selfcheck_writes() {
    let text = r#"{"checks":[{"name":"HDMI 1","ok":true,"what":"Dell Inc. U2419H"},{"name":"HDMI 2","ok":false,"what":""},{"name":"USB DMX","ok":false,"what":""},{"name":"Touch","ok":true,"what":"ELAN Touchscreen"}]}"#;
    let result: SelfCheck = serde_json::from_str(text).unwrap();
    assert_eq!(result.checks.len(), 4);
    assert!(result.checks[0].ok && !result.checks[1].ok);
    assert!(hint("HDMI 2").contains("HDMI 2"));
}
