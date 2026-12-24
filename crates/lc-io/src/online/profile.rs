//! The Zcenery profile (D175): one account for the library and for updates, in Studio only.
//!
//! It is the library's own account. Signing in happens in the browser, on the library page, with
//! Google (single sign-on); Studio never sees a password:
//! 1. Studio makes a random secret, listens on this computer only and opens the library page with
//!    its port and the secret's SHA-256.
//! 2. After a yes there, the page sends the browser to Studio's port with a one-time ticket.
//! 3. Studio trades ticket + secret for a token. A ticket without the secret is worth nothing.
//!
//! The token is kept in `profile.json` in Studio's data folder (readable by this user only). The
//! console stays offline and never calls this module.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::stick::keys::hex;

/// Where the library lives unless Studio's settings say otherwise.
pub const SERVER: &str = "https://zcenery.nl";
const FILE: &str = "profile.json";
const TIMEOUT: Duration = Duration::from_secs(20);
/// How long Studio waits for the browser: the ticket's own life on the server.
const WAIT: Duration = Duration::from_secs(10 * 60);

/// A signed-in Zcenery profile.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profile {
    /// Account name: 3 to 24 lower-case letters, digits, - or _.
    pub name: String,
    /// Name shown in the library.
    pub display: String,
    /// The library server, like `https://zcenery.nl`.
    pub server: String,
    token: String,
}

impl Profile {
    /// The `Authorization` header value for the library.
    #[must_use]
    pub fn bearer(&self) -> String {
        format!("Bearer {}", self.token)
    }
}

/// The profile saved in `data`, if someone signed in.
#[must_use]
pub fn current(data: &Path) -> Option<Profile> {
    let text = std::fs::read_to_string(data.join(FILE)).ok()?;
    let profile: Profile = serde_json::from_str(&text).ok()?;
    token_ok(&profile.token).then_some(profile)
}

/// Signs in through the browser and keeps the profile in `data`. Waits until the browser comes
/// back, `stop` is set or ten minutes went by, so call it on its own thread.
///
/// # Errors
/// The server's own message, why it could not be reached, or that nothing came back.
pub fn sign_in(data: &Path, server: &str, stop: &AtomicBool) -> Result<Profile, String> {
    sign_in_with(&Web, data, server, &open_page, stop)
}

/// Signs out: the server forgets the token (best effort) and the profile file goes.
pub fn sign_out(data: &Path) {
    sign_out_with(&Web, data);
}

/// Talks to the library: as a profile, or without one for public reads.
#[derive(Clone, Debug)]
pub struct Library {
    server: String,
    bearer: Option<String>,
}

impl Library {
    /// The library as this profile.
    #[must_use]
    pub fn new(profile: &Profile) -> Self {
        Self {
            server: profile.server.clone(),
            bearer: Some(profile.bearer()),
        }
    }

    /// The public library, for reading without signing in.
    #[must_use]
    pub fn public(server: &str) -> Self {
        Self {
            server: server.to_owned(),
            bearer: None,
        }
    }

    /// GET a path like `/api/library?q=spot`.
    ///
    /// # Errors
    /// The server's own message or why it could not be reached.
    pub fn get(&self, path: &str) -> Result<Value, String> {
        self.call(&Web, "GET", path, None)
    }

    /// POST JSON to a path.
    ///
    /// # Errors
    /// The server's own message or why it could not be reached.
    pub fn post(&self, path: &str, body: &Value) -> Result<Value, String> {
        self.call(&Web, "POST", path, Some(body))
    }

    /// DELETE a path.
    ///
    /// # Errors
    /// The server's own message or why it could not be reached.
    pub fn delete(&self, path: &str) -> Result<Value, String> {
        self.call(&Web, "DELETE", path, None)
    }

    fn call(
        &self,
        web: &dyn Http,
        method: &str,
        path: &str,
        body: Option<&Value>,
    ) -> Result<Value, String> {
        if !path.starts_with("/api/") {
            return Err(format!("not a library path: {path}"));
        }
        let url = format!("{}{path}", base(&self.server)?);
        answer(web.send(method, &url, self.bearer.as_deref(), body))
    }
}

/// One HTTP call: (status, body). A trait so the tests need no server.
trait Http {
    fn send(
        &self,
        method: &str,
        url: &str,
        bearer: Option<&str>,
        body: Option<&Value>,
    ) -> Result<(u16, String), String>;
}

/// The real web: HTTPS with ring and the webpki roots.
struct Web;

/// An HTTPS client for Studio's calls (the library, updates). `timeout`: for the whole call.
pub(crate) fn agent(timeout: Option<Duration>) -> ureq::Agent {
    // ring, not aws-lc: it builds for every Studio target (Windows, Mac, arm64) without a
    // C toolchain for aws-lc. rustls marks it deprecated only for lacking post-quantum key
    // exchange; TLS 1.3 and 1.2 stay sound.
    #[allow(deprecated)]
    let provider = rustls::crypto::ring::default_provider();
    let tls = ureq::tls::TlsConfig::builder()
        .provider(ureq::tls::TlsProvider::Rustls)
        .root_certs(ureq::tls::RootCerts::WebPki)
        .unversioned_rustls_crypto_provider(Arc::new(provider))
        .build();
    ureq::Agent::config_builder()
        .tls_config(tls)
        .http_status_as_error(false)
        .timeout_global(timeout)
        .build()
        .new_agent()
}

impl Http for Web {
    fn send(
        &self,
        method: &str,
        url: &str,
        bearer: Option<&str>,
        body: Option<&Value>,
    ) -> Result<(u16, String), String> {
        let agent = agent(Some(TIMEOUT));
        let request = ureq::http::Request::builder()
            .method(method)
            .uri(url)
            .header("Accept", "application/json");
        let request = match bearer {
            Some(bearer) => request.header("Authorization", bearer),
            None => request,
        };
        let text = body.map(Value::to_string).unwrap_or_default();
        let request = request
            .header("Content-Type", "application/json")
            .body(text)
            .map_err(|error| error.to_string())?;
        let mut response = agent.run(request).map_err(|error| error.to_string())?;
        let status = response.status().as_u16();
        let text = response
            .body_mut()
            .with_config()
            .limit(16 * 1024 * 1024)
            .read_to_string()
            .map_err(|error| error.to_string())?;
        Ok((status, text))
    }
}

/// `https://host` without a trailing slash; plain http only for this computer (tests, a local
/// library server).
fn base(server: &str) -> Result<String, String> {
    let server = server.trim().trim_end_matches('/');
    let local = ["http://localhost", "http://127.0.0.1", "http://[::1]"]
        .iter()
        .any(|local| {
            server
                .strip_prefix(local)
                .is_some_and(|rest| rest.is_empty() || rest.starts_with(':'))
        });
    if server.starts_with("https://") || local {
        Ok(server.to_owned())
    } else {
        Err(format!("the library needs https: {server}"))
    }
}

/// The JSON of a 2xx answer, or the server's `error` text.
fn answer(sent: Result<(u16, String), String>) -> Result<Value, String> {
    let (status, text) = sent.map_err(|error| format!("could not reach the library: {error}"))?;
    let value: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    if (200..300).contains(&status) {
        Ok(value)
    } else {
        Err(value
            .get("error")
            .and_then(Value::as_str)
            .map_or_else(|| format!("the library answered {status}"), str::to_owned))
    }
}

/// The server's tokens are 48 hex digits.
fn token_ok(token: &str) -> bool {
    token.len() == 48 && token.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn sign_in_with(
    web: &dyn Http,
    data: &Path,
    server: &str,
    open: &dyn Fn(&str) -> Result<(), String>,
    stop: &AtomicBool,
) -> Result<Profile, String> {
    let server = base(server)?;
    let listener =
        TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).map_err(|error| error.to_string())?;
    let port = listener
        .local_addr()
        .map_err(|error| error.to_string())?
        .port();
    let mut bytes = [0; 32];
    getrandom::getrandom(&mut bytes).map_err(|error| error.to_string())?;
    let secret = hex(&bytes);
    let challenge = hex(&Sha256::digest(secret.as_bytes()));
    open(&format!(
        "{server}/library.html?studio={port}&c={challenge}"
    ))?;
    let ticket = wait_for_ticket(&listener, &server, stop)?;
    let body = json!({ "ticket": ticket, "secret": secret });
    account(web, data, &server, &body)
}

/// Waits for the browser to come by with `/?ticket=…`, and sends it on to the library page.
fn wait_for_ticket(
    listener: &TcpListener,
    server: &str,
    stop: &AtomicBool,
) -> Result<String, String> {
    listener
        .set_nonblocking(true)
        .map_err(|error| error.to_string())?;
    let until = Instant::now() + WAIT;
    while Instant::now() < until {
        if stop.load(Ordering::Relaxed) {
            return Err("signing in was stopped".to_owned());
        }
        match listener.accept() {
            // Anything else that knocks (a favicon, a port scan) gets no answer.
            Ok((stream, _)) => {
                if let Some(ticket) = ticket_from(stream, server) {
                    return Ok(ticket);
                }
            }
            Err(_) => std::thread::sleep(Duration::from_millis(100)),
        }
    }
    Err("nothing came back from the browser: try again".to_owned())
}

/// The ticket in one browser request, if it has one.
fn ticket_from(mut stream: TcpStream, server: &str) -> Option<String> {
    stream.set_nonblocking(false).ok()?;
    stream.set_read_timeout(Some(Duration::from_secs(2))).ok()?;
    let mut line = String::new();
    BufReader::new((&stream).take(2048))
        .read_line(&mut line)
        .ok()?;
    let ticket = line
        .strip_prefix("GET /?ticket=")?
        .split(' ')
        .next()?
        .to_owned();
    let fits = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_';
    if ticket.is_empty() || !ticket.bytes().all(fits) {
        return None;
    }
    // On to the library page, so the ticket does not stay in the address bar.
    let _ = write!(
        stream,
        "HTTP/1.1 302 Found\r\nLocation: {server}/library.html#studio-done\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
    );
    Some(ticket)
}

/// Opens a web page in this computer's browser.
///
/// # Errors
/// The browser could not be started.
pub fn open_page(url: &str) -> Result<(), String> {
    let mut command = if cfg!(target_os = "windows") {
        // Not `cmd /C start`: cmd reads the & in a web address as the end of the command.
        let mut command = crate::stick::disks::quiet("rundll32");
        command.arg("url.dll,FileProtocolHandler");
        command
    } else if cfg!(target_os = "macos") {
        std::process::Command::new("open")
    } else {
        std::process::Command::new("xdg-open")
    };
    command
        .arg(url)
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("could not open the browser: {error}"))
}

fn account(web: &dyn Http, data: &Path, server: &str, body: &Value) -> Result<Profile, String> {
    let url = format!("{server}/api/sign-in/studio/token");
    let value = answer(web.send("POST", &url, None, Some(body)))?;
    let token = value.get("token").and_then(Value::as_str).unwrap_or("");
    let user = value.get("user").unwrap_or(&Value::Null);
    let name = user.get("name").and_then(Value::as_str).unwrap_or("");
    if !token_ok(token) || name.is_empty() {
        return Err("the library sent an answer Studio does not understand".to_owned());
    }
    let profile = Profile {
        name: name.to_owned(),
        display: user
            .get("display")
            .and_then(Value::as_str)
            .unwrap_or(name)
            .to_owned(),
        server: server.to_owned(),
        token: token.to_owned(),
    };
    keep(data, &profile)?;
    Ok(profile)
}

fn sign_out_with(web: &dyn Http, data: &Path) {
    if let Some(profile) = current(data) {
        // Best effort: offline, the token simply runs out after 90 days.
        let _ = Library::new(&profile).call(web, "POST", "/api/account/logout", None);
    }
    let _ = std::fs::remove_file(path(data));
}

fn path(data: &Path) -> PathBuf {
    data.join(FILE)
}

/// Writes the profile so only this user can read it.
fn keep(data: &Path, profile: &Profile) -> Result<(), String> {
    let text = serde_json::to_string(profile).map_err(|error| error.to_string())?;
    write_private(data, FILE, &text)
}

/// Writes `name` in `dir` so only this user can read it, all at once (a new file, then renamed).
pub(crate) fn write_private(dir: &Path, name: &str, text: &str) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|error| error.to_string())?;
    let temp = dir.join(format!("{name}.new"));
    write_file(&temp, text).map_err(|error| error.to_string())?;
    std::fs::rename(&temp, dir.join(name)).map_err(|error| error.to_string())
}

#[cfg(unix)]
fn write_file(file: &Path, text: &str) -> std::io::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    let _ = std::fs::remove_file(file);
    let mut out = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(file)?;
    out.write_all(text.as_bytes())
}

/// On Windows the data folder is already the user's own (`%APPDATA%`).
#[cfg(not(unix))]
fn write_file(file: &Path, text: &str) -> std::io::Result<()> {
    std::fs::write(file, text)
}

#[cfg(test)]
#[path = "../../tests/online/profile.rs"]
mod tests;
