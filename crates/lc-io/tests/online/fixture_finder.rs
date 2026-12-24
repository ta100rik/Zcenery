use super::*;
use std::sync::atomic::{AtomicUsize, Ordering};

/// GDTF Share and GitHub as the tests want them: the session `s=1`, ending after the
/// first list when `expire` is set.
struct Fake {
    logins: AtomicUsize,
    lists: AtomicUsize,
    expire: bool,
}

fn reply(status: u16, body: &str) -> Result<Reply, String> {
    Ok(Reply {
        status,
        body: body.as_bytes().to_vec(),
        cookies: Vec::new(),
    })
}

impl Web for Fake {
    fn get(&self, url: &str, cookie: Option<&str>) -> Result<Reply, String> {
        if url == OFL_DOWNLOAD {
            let gz = crate::online::tar_gz::tests::tar_gz(&[
                (
                    "ofl-master/fixtures/manufacturers.json",
                    r#"{"cameo":{"name":"Cameo"},"acme":{"name":"Acme"}}"#,
                ),
                (
                    "ofl-master/fixtures/cameo/flat-pro-18.json",
                    r#"{"name":"Flat Pro 18","categories":["Color Changer"]}"#,
                ),
                (
                    "ofl-master/fixtures/acme/spot-300.json",
                    r#"{"name":"Spot 300","categories":["Moving Head","Color Changer"]}"#,
                ),
                ("ofl-master/README.md", "readme"),
            ]);
            return Ok(Reply {
                status: 200,
                body: gz,
                cookies: Vec::new(),
            });
        }
        if url == qlc::QLC_DOWNLOAD {
            let qxf = |maker: &str, model: &str, kind: &str| {
                format!(
                    "<!DOCTYPE FixtureDefinition><FixtureDefinition><Manufacturer>{maker}</Manufacturer><Model>{model}</Model><Type>{kind}</Type></FixtureDefinition>"
                )
            };
            let (same, laser) = (
                qxf("Cameo", "Flat Pro 18", "Color Changer"),
                qxf("Acme", "Laser 1", "Laser"),
            );
            let gz = crate::online::tar_gz::tests::tar_gz(&[
                (
                    "qlcplus-master/resources/fixtures/Cameo/Cameo-Flat-Pro-18.qxf",
                    &same,
                ),
                (
                    "qlcplus-master/resources/fixtures/Acme/Acme-Laser-1.qxf",
                    &laser,
                ),
                (
                    "qlcplus-master/resources/fixtures/FixturesMap.xml",
                    "<FixturesMap/>",
                ),
            ]);
            return Ok(Reply {
                status: 200,
                body: gz,
                cookies: Vec::new(),
            });
        }
        if url == format!("{}Acme/Acme-Laser-1.qxf", qlc::QLC_RAW) {
            return reply(200, "<FixtureDefinition/>");
        }
        if url.ends_with("cameo/flat-pro-18.json") {
            return reply(200, r#"{"name":"Flat Pro 18"}"#);
        }
        if url.starts_with(SHARE) {
            let session =
                cookie == Some(format!("s={}", self.logins.load(Ordering::SeqCst)).as_str());
            if !session {
                return reply(401, r#"{"result":false,"error":"not signed in"}"#);
            }
            if url.ends_with("getList.php") {
                if self.expire && self.lists.fetch_add(1, Ordering::SeqCst) == 0 {
                    self.logins.fetch_add(100, Ordering::SeqCst);
                    return reply(401, r#"{"result":false}"#);
                }
                return reply(
                    200,
                    r#"{"result":true,"list":[
                    {"rid":7,"fixture":"Spot 300","manufacturer":"Acme","revision":"v1","uploader":"User","modes":[{"name":"m","dmxfootprint":16}]},
                    {"rid":8,"fixture":"Spot 300","manufacturer":"Acme","revision":"","uploader":"Manuf.","modes":[{"name":"a","dmxfootprint":8},{"name":"b","dmxfootprint":"12"}]}]}"#,
                );
            }
            if url.ends_with("rid=8") {
                return reply(200, "PK-zip");
            }
        }
        reply(404, "")
    }

    fn post_json(&self, url: &str, body: &Value) -> Result<Reply, String> {
        assert_eq!(url, format!("{SHARE}login.php"));
        if body["password"] != "secret" {
            return reply(
                401,
                r#"{"result":false,"error":"No valid user or password provided."}"#,
            );
        }
        let n = self.logins.fetch_add(1, Ordering::SeqCst) + 1;
        Ok(Reply {
            status: 200,
            body: br#"{"result":true}"#.to_vec(),
            cookies: vec![format!("s={n}")],
        })
    }
}

fn online(dir: &Path, expire: bool) -> Online {
    Online::with(
        dir,
        Box::new(Fake {
            logins: AtomicUsize::new(0),
            lists: AtomicUsize::new(0),
            expire,
        }),
    )
}

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("zc-online-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn the_open_fixture_library_needs_no_account() {
    let dir = temp("ofl");
    let online = online(&dir, false);
    assert!(
        online.search("lat").hits.is_empty(),
        "words start, not middles"
    );
    let Found { hits, errors, .. } = online.search("flat cameo");
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(hits.len(), 1);
    assert_eq!(
        (hits[0].maker.as_str(), hits[0].model.as_str()),
        ("Cameo", "Flat Pro 18")
    );
    assert_eq!(
        online.fetch(&hits[0]).unwrap(),
        Fetched::Ofl(r#"{"name":"Flat Pro 18"}"#.into())
    );
    // The list is kept: no account, no GDTF Share.
    assert!(cache_dir(&dir).join(OFL_KEPT).exists());
    assert!(share_user(&dir).is_none());
}

#[test]
fn gdtf_share_with_the_users_own_account_makers_first() {
    let dir = temp("share");
    let online = online(&dir, false);
    assert!(online.share_sign_in("zyad", "wrong").is_err());
    assert!(share_user(&dir).is_none(), "a wrong password is not kept");
    online.share_sign_in("zyad", "secret").unwrap();
    assert_eq!(share_user(&dir).as_deref(), Some("zyad"));
    let Found { hits, errors, .. } = online.search("acme spot");
    assert!(errors.is_empty(), "{errors:?}");
    let order: Vec<_> = hits.iter().map(|hit| (hit.source, hit.by_maker)).collect();
    assert_eq!(
        order,
        [
            (Source::GdtfShare, true),
            (Source::Ofl, false),
            (Source::GdtfShare, false)
        ]
    );
    assert_eq!(hits[0].about, "8 ch, 12 ch");
    assert_eq!(hits[2].about, "v1 · 16 ch");
    assert_eq!(
        online.fetch(&hits[0]).unwrap(),
        Fetched::Gdtf(b"PK-zip".to_vec())
    );
    share_sign_out(&dir);
    assert!(share_user(&dir).is_none());
}

#[test]
fn an_ended_gdtf_share_session_signs_in_again() {
    let dir = temp("again");
    let online = online(&dir, true);
    online.share_sign_in("zyad", "secret").unwrap();
    let Found { hits, errors, .. } = online.search("spot 300");
    assert!(errors.is_empty(), "{errors:?}");
    assert!(hits.iter().any(|hit| hit.source == Source::GdtfShare));
}

#[test]
fn keys_become_words() {
    assert_eq!(words("flat-pro-18"), "Flat Pro 18");
    assert_eq!(words("mac-aura-xb"), "Mac Aura Xb");
}

#[test]
fn a_model_number_is_found_inside_a_word_and_brands_list_every_fixture() {
    let dir = temp("brands");
    let online = online(&dir, false);
    let found = online.search("18");
    assert!(
        found.hits.iter().any(|hit| hit.model == "Flat Pro 18"),
        "{found:?}"
    );
    let (brands, errors) = online.groups(Grouping::Brand);
    assert!(errors.is_empty(), "{errors:?}");
    let cameo = brands.iter().find(|brand| brand.name == "Cameo").unwrap();
    let all = online.group(Grouping::Brand, "cameo");
    assert_eq!(all.total, cameo.fixtures);
    assert!(all.hits.iter().all(|hit| hit.maker == "Cameo"));
}

#[test]
fn fixtures_are_browsed_by_their_type_of_light() {
    let dir = temp("types");
    let online = online(&dir, false);
    let (types, errors) = online.groups(Grouping::Type);
    assert!(errors.is_empty(), "{errors:?}");
    let named: Vec<(&str, usize)> = types
        .iter()
        .map(|t| (t.name.as_str(), t.fixtures))
        .collect();
    assert_eq!(
        named,
        [("Color Changer", 2), ("Laser", 1), ("Moving Head", 1)],
        "the QLC+ copy of the Flat Pro 18 is not counted twice"
    );
    let heads = online.group(Grouping::Type, "moving head");
    assert_eq!(heads.hits.len(), 1);
    assert_eq!(heads.hits[0].model, "Spot 300");
}

#[test]
fn qlc_needs_no_account_and_a_fixture_both_libraries_have_shows_once() {
    let dir = temp("qlc");
    let online = online(&dir, false);
    let Found { hits, errors, .. } = online.search("acme laser");
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].source, Source::Qlc);
    assert_eq!(
        online.fetch(&hits[0]).unwrap(),
        Fetched::Qlc("<FixtureDefinition/>".into())
    );
    let flat = online.search("flat pro 18").hits;
    let sources: Vec<Source> = flat.iter().map(|hit| hit.source).collect();
    assert_eq!(
        sources,
        [Source::Ofl],
        "once, from the Open Fixture Library"
    );
}
