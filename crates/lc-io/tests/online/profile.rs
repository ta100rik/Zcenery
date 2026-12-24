use super::*;
use std::cell::RefCell;

/// One call: method, url, bearer, body.
type Asked = (String, String, Option<String>, Option<Value>);

/// Answers in turn and remembers what was asked.
struct Fake {
    answers: RefCell<Vec<(u16, String)>>,
    asked: RefCell<Vec<Asked>>,
}

impl Fake {
    fn new(answers: &[(u16, Value)]) -> Self {
        Self {
            answers: RefCell::new(
                answers
                    .iter()
                    .rev()
                    .map(|(status, body)| (*status, body.to_string()))
                    .collect(),
            ),
            asked: RefCell::new(Vec::new()),
        }
    }
}

impl Http for Fake {
    fn send(
        &self,
        method: &str,
        url: &str,
        bearer: Option<&str>,
        body: Option<&Value>,
    ) -> Result<(u16, String), String> {
        self.asked.borrow_mut().push((
            method.to_owned(),
            url.to_owned(),
            bearer.map(str::to_owned),
            body.cloned(),
        ));
        self.answers
            .borrow_mut()
            .pop()
            .ok_or_else(|| "offline".to_owned())
    }
}

fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("zcenery-profile-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

const TOKEN: &str = "0123456789abcdef0123456789abcdef0123456789abcdef";

/// A browser that says yes at once: it comes back with a ticket on the port it was given.
fn browser(url: &str) -> Result<(), String> {
    let query = url.split_once("/library.html?studio=").unwrap().1;
    let (port, challenge) = query.split_once("&c=").unwrap();
    assert_eq!(challenge.len(), 64);
    let address = format!("127.0.0.1:{port}");
    std::thread::spawn(move || {
        for path in ["/favicon.ico", "/?ticket=<b>", "/?ticket=Tick_et-1"] {
            let mut stream = TcpStream::connect(&address).unwrap();
            write!(stream, "GET {path} HTTP/1.1\r\n\r\n").unwrap();
            let mut answer = String::new();
            let _ = stream.read_to_string(&mut answer);
            assert_eq!(answer.contains("302 Found"), path.ends_with("-1"));
        }
    });
    Ok(())
}

fn sign_in(fake: &Fake, data: &Path, server: &str) -> Result<Profile, String> {
    sign_in_with(fake, data, server, &browser, &AtomicBool::new(false))
}

#[test]
fn signing_in_through_the_browser_keeps_the_token_d175() {
    let data = folder("in");
    let fake = Fake::new(&[(
        200,
        json!({ "user": { "name": "lisa", "display": "Lisa L" }, "token": TOKEN }),
    )]);
    let profile = sign_in(&fake, &data, "https://zcenery.nl/").unwrap();
    assert_eq!(profile.name, "lisa");
    assert_eq!(profile.display, "Lisa L");
    assert_eq!(profile.server, "https://zcenery.nl");
    assert_eq!(profile.bearer(), format!("Bearer {TOKEN}"));
    let asked = fake.asked.borrow();
    assert_eq!(asked[0].1, "https://zcenery.nl/api/sign-in/studio/token");
    let sent = asked[0].3.as_ref().unwrap();
    assert_eq!(sent["ticket"], "Tick_et-1");
    let secret = sent["secret"].as_str().unwrap();
    assert_eq!(secret.len(), 64);
    let saved = std::fs::read_to_string(data.join(FILE)).unwrap();
    assert!(saved.contains(TOKEN) && !saved.contains(secret));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(data.join(FILE))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600);
    }
    assert_eq!(current(&data), Some(profile));
    let _ = std::fs::remove_dir_all(&data);
}

#[test]
fn the_servers_own_message_comes_back_and_nothing_is_kept_d175() {
    let data = folder("wrong");
    let fake = Fake::new(&[(
        403,
        json!({ "error": "This sign-in is too old: start again." }),
    )]);
    let error = sign_in(&fake, &data, "https://zcenery.nl").unwrap_err();
    assert_eq!(error, "This sign-in is too old: start again.");
    assert_eq!(current(&data), None);
    let offline = Fake::new(&[]);
    let error = sign_in(&offline, &data, "https://zcenery.nl").unwrap_err();
    assert!(error.starts_with("could not reach the library"), "{error}");
    let stopped = AtomicBool::new(true);
    let nothing = |_: &str| Ok(());
    let error = sign_in_with(&offline, &data, "https://zcenery.nl", &nothing, &stopped);
    assert_eq!(error.unwrap_err(), "signing in was stopped");
}

#[test]
fn only_https_except_on_this_computer_d175() {
    assert!(base("http://zcenery.nl").is_err());
    assert!(base("http://localhost.evil.com").is_err());
    assert_eq!(
        base("http://localhost:8080/").unwrap(),
        "http://localhost:8080"
    );
    assert_eq!(base("https://zcenery.nl").unwrap(), "https://zcenery.nl");
    let library = Library::public("https://zcenery.nl");
    assert!(
        library
            .call(&Fake::new(&[]), "GET", "https://evil.com", None)
            .is_err()
    );
}

#[test]
fn the_library_sends_the_token_and_signing_out_forgets_it_d175() {
    let data = folder("out");
    let fake = Fake::new(&[
        (201, json!({ "user": { "name": "lisa" }, "token": TOKEN })),
        (200, json!({ "files": [] })),
        (200, json!({ "ok": true })),
    ]);
    let profile = sign_in(&fake, &data, "https://zcenery.nl").unwrap();
    assert_eq!(profile.display, "lisa", "the server's answer wins");
    let files = Library::new(&profile)
        .call(&fake, "GET", "/api/library?mine=1", None)
        .unwrap();
    assert_eq!(files["files"], json!([]));
    sign_out_with(&fake, &data);
    let asked = fake.asked.borrow();
    assert_eq!(
        asked[1].2.as_deref(),
        Some(format!("Bearer {TOKEN}").as_str())
    );
    assert_eq!(asked[2].1, "https://zcenery.nl/api/account/logout");
    assert_eq!(current(&data), None);
    let _ = std::fs::remove_dir_all(&data);
}

#[test]
fn a_damaged_profile_file_means_signed_out_d175() {
    let data = folder("bad");
    std::fs::create_dir_all(&data).unwrap();
    std::fs::write(
        data.join(FILE),
        "{\"name\":\"x\",\"display\":\"x\",\"server\":\"s\",\"token\":\"short\"}",
    )
    .unwrap();
    assert_eq!(current(&data), None);
    std::fs::write(data.join(FILE), "not json").unwrap();
    assert_eq!(current(&data), None);
    let _ = std::fs::remove_dir_all(&data);
}
