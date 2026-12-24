//! Finding fixtures online (Zyad picked it, 20 Dec): the Open Fixture Library and GDTF Share.
//! Studio only: the console stays offline and never calls this module.
//!
//! - Open Fixture Library: no account. The list of fixture files comes from the library's own
//!   GitHub repository (kept a week), a fixture file from its raw copy there.
//! - GDTF Share: each user signs in with their own free gdtf-share.com account, as the GDTF
//!   Share rules ask. Name and password are kept in `gdtf-share.json` in Studio's data folder
//!   (readable by this user only), because a GDTF Share session ends after two hours. The list
//!   is kept two hours, as GDTF Share recommends; fixture files are not kept.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// The whole Open Fixture Library in one download (about 3 MB): every fixture's file, so
/// the list has each fixture's real name and its types of light.
const OFL_DOWNLOAD: &str =
    "https://codeload.github.com/OpenLightingProject/open-fixture-library/tar.gz/refs/heads/master";
/// Where the list is kept. A new name when what is kept changes, so an old list is not used.
const OFL_KEPT: &str = "ofl-with-types.json";
const OFL_RAW: &str =
    "https://raw.githubusercontent.com/OpenLightingProject/open-fixture-library/master/fixtures/";
const SHARE: &str = "https://gdtf-share.com/apis/public/";
const ACCOUNT: &str = "gdtf-share.json";
const OFL_KEEP: u64 = 7 * 24 * 3600;
const SHARE_KEEP: u64 = 2 * 3600;
const TIMEOUT: Duration = Duration::from_secs(60);
/// The most hits one search shows.
pub const MOST: usize = 60;

/// What a search found: the first hits, how many matched in all, and what could not be
/// searched (the hits from the other source still come).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Found {
    pub hits: Vec<Hit>,
    pub total: usize,
    pub errors: Vec<String>,
}

/// How fixtures can be browsed (Zyad, 24 Dec: by brand, or by type of light).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grouping {
    Brand,
    /// The Open Fixture Library's categories: Moving Head, Color Changer, Laser and so on.
    /// GDTF Share's list has none.
    Type,
}

/// A brand or a type of light, and how many fixtures the libraries have of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    pub name: String,
    pub fixtures: usize,
}

/// Where a fixture was found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Ofl,
    GdtfShare,
    /// The fixture library of the free QLC+ lighting software (Zyad, 24 Dec), no account.
    Qlc,
}

/// One fixture found online.
#[derive(Clone, Debug, PartialEq)]
pub struct Hit {
    pub source: Source,
    pub maker: String,
    pub model: String,
    /// What else to know: GDTF Share's uploader and the DMX modes.
    pub about: String,
    /// GDTF Share: uploaded by the maker itself.
    pub by_maker: bool,
    /// Its types of light (Open Fixture Library only).
    pub types: Vec<String>,
    /// OFL: `maker/key`; GDTF Share: the revision id.
    id: String,
}

/// A downloaded fixture file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fetched {
    /// An Open Fixture Library `.json`.
    Ofl(String),
    /// A QLC+ `.qxf`.
    Qlc(String),
    /// A `.gdtf` file.
    Gdtf(Vec<u8>),
}

/// The GDTF Share account kept in Studio's data folder.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Account {
    user: String,
    password: String,
}

/// The name of the GDTF Share account Studio signs in with, if one is kept.
#[must_use]
pub fn share_user(data: &Path) -> Option<String> {
    account(data).map(|account| account.user)
}

fn account(data: &Path) -> Option<Account> {
    let text = std::fs::read_to_string(data.join(ACCOUNT)).ok()?;
    serde_json::from_str(&text).ok()
}

/// Forgets the GDTF Share account and its list.
pub fn share_sign_out(data: &Path) {
    let _ = std::fs::remove_file(data.join(ACCOUNT));
    let _ = std::fs::remove_file(cache_dir(data).join("gdtf-share.json"));
}

fn cache_dir(data: &Path) -> PathBuf {
    data.join("online")
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

/// An answer from the web.
struct Reply {
    status: u16,
    body: Vec<u8>,
    /// `name=value` of every Set-Cookie.
    cookies: Vec<String>,
}

/// One HTTP call. A trait so the tests need no server.
trait Web: Send + Sync {
    fn get(&self, url: &str, cookie: Option<&str>) -> Result<Reply, String>;
    fn post_json(&self, url: &str, body: &Value) -> Result<Reply, String>;
}

struct Https;

impl Https {
    fn run(&self, request: ureq::http::Request<String>) -> Result<Reply, String> {
        let agent = crate::online::profile::agent(Some(TIMEOUT));
        let mut response = agent.run(request).map_err(|err| err.to_string())?;
        let cookies = response
            .headers()
            .get_all("set-cookie")
            .iter()
            .filter_map(|value| value.to_str().ok())
            .filter_map(|value| value.split(';').next())
            .map(|value| value.trim().to_owned())
            .collect();
        let status = response.status().as_u16();
        let body = response
            .body_mut()
            .with_config()
            .limit(64 * 1024 * 1024)
            .read_to_vec()
            .map_err(|err| err.to_string())?;
        Ok(Reply {
            status,
            body,
            cookies,
        })
    }
}

impl Web for Https {
    fn get(&self, url: &str, cookie: Option<&str>) -> Result<Reply, String> {
        let request = ureq::http::Request::builder()
            .method("GET")
            .uri(url)
            .header("User-Agent", "Zcenery-Studio");
        let request = match cookie {
            Some(cookie) => request.header("Cookie", cookie),
            None => request,
        };
        self.run(request.body(String::new()).map_err(|err| err.to_string())?)
    }

    fn post_json(&self, url: &str, body: &Value) -> Result<Reply, String> {
        let request = ureq::http::Request::builder()
            .method("POST")
            .uri(url)
            .header("User-Agent", "Zcenery-Studio")
            .header("Content-Type", "application/json")
            .body(body.to_string())
            .map_err(|err| err.to_string())?;
        self.run(request)
    }
}

/// A list kept on disk: when it was fetched, and the hits.
#[derive(Default, Serialize, Deserialize)]
struct Kept {
    at: u64,
    items: Vec<Item>,
}

#[derive(Clone, Serialize, Deserialize)]
struct Item {
    maker: String,
    model: String,
    about: String,
    #[serde(default)]
    by_maker: bool,
    #[serde(default)]
    types: Vec<String>,
    id: String,
}

/// Finds fixtures online and downloads them. Make one per Studio and keep it: it holds the
/// GDTF Share session.
pub struct Online {
    data: PathBuf,
    web: Box<dyn Web>,
    cookie: Mutex<Option<String>>,
}

impl Online {
    #[must_use]
    pub fn new(data: &Path) -> Self {
        Self::with(data, Box::new(Https))
    }

    fn with(data: &Path, web: Box<dyn Web>) -> Self {
        Self {
            data: data.to_owned(),
            web,
            cookie: Mutex::new(None),
        }
    }

    /// Signs in to GDTF Share and keeps the account for later starts.
    ///
    /// # Errors
    /// Wrong name or password, or GDTF Share could not be reached.
    pub fn share_sign_in(&self, user: &str, password: &str) -> Result<(), String> {
        let account = Account {
            user: user.trim().to_owned(),
            password: password.to_owned(),
        };
        self.login(&account)?;
        let text = serde_json::to_string(&account).map_err(|err| err.to_string())?;
        crate::online::profile::write_private(&self.data, ACCOUNT, &text)?;
        let _ = std::fs::remove_file(cache_dir(&self.data).join("gdtf-share.json"));
        Ok(())
    }

    fn login(&self, account: &Account) -> Result<String, String> {
        let reply = self
            .web
            .post_json(
                &format!("{SHARE}login.php"),
                &json!({ "user": account.user, "password": account.password }),
            )
            .map_err(|err| format!("could not reach GDTF Share: {err}"))?;
        let answer: Value = serde_json::from_slice(&reply.body).unwrap_or(Value::Null);
        if reply.status != 200 || answer["result"] != json!(true) {
            return Err(answer["error"].as_str().map_or_else(
                || format!("GDTF Share answered {}", reply.status),
                str::to_owned,
            ));
        }
        let cookie = reply.cookies.join("; ");
        if let Ok(mut kept) = self.cookie.lock() {
            *kept = Some(cookie.clone());
        }
        Ok(cookie)
    }

    /// A GET on GDTF Share with the session, signing in again once when it ended.
    fn share_get(&self, what: &str) -> Result<Reply, String> {
        let account = account(&self.data).ok_or("sign in to GDTF Share first")?;
        let kept = self.cookie.lock().ok().and_then(|kept| kept.clone());
        let cookie = match kept {
            Some(cookie) => cookie,
            None => self.login(&account)?,
        };
        let url = format!("{SHARE}{what}");
        let reach = |err: String| format!("could not reach GDTF Share: {err}");
        let mut reply = self.web.get(&url, Some(&cookie)).map_err(reach)?;
        if reply.status == 401 {
            let cookie = self.login(&account)?;
            reply = self.web.get(&url, Some(&cookie)).map_err(reach)?;
        }
        if reply.status == 200 {
            Ok(reply)
        } else {
            let answer: Value = serde_json::from_slice(&reply.body).unwrap_or(Value::Null);
            Err(answer["error"].as_str().map_or_else(
                || format!("GDTF Share answered {}", reply.status),
                str::to_owned,
            ))
        }
    }

    fn kept(&self, name: &str, keep: u64) -> Option<Kept> {
        let text = std::fs::read_to_string(cache_dir(&self.data).join(name)).ok()?;
        let kept: Kept = serde_json::from_str(&text).ok()?;
        (now().saturating_sub(kept.at) < keep).then_some(kept)
    }

    fn keep(&self, name: &str, items: &[Item]) {
        let dir = cache_dir(&self.data);
        let _ = std::fs::create_dir_all(&dir);
        let kept = json!({ "at": now(), "items": items });
        let _ = std::fs::write(dir.join(name), kept.to_string());
    }

    fn ofl_list(&self) -> Result<Vec<Item>, String> {
        if let Some(kept) = self.kept(OFL_KEPT, OFL_KEEP) {
            return Ok(kept.items);
        }
        let reach = |err: String| format!("could not reach the Open Fixture Library: {err}");
        let reply = self.web.get(OFL_DOWNLOAD, None).map_err(reach)?;
        if reply.status != 200 {
            return Err(format!(
                "the Open Fixture Library answered {}",
                reply.status
            ));
        }
        let files = super::tar_gz::files_where(&reply.body, |path| {
            path.contains("/fixtures/") && path.ends_with(".json")
        })
        .map_err(reach)?;
        let items = ofl_items(&files);
        if items.is_empty() {
            return Err("the Open Fixture Library list was empty".into());
        }
        self.keep(OFL_KEPT, &items);
        Ok(items)
    }

    fn share_list(&self) -> Result<Vec<Item>, String> {
        if let Some(kept) = self.kept("gdtf-share.json", SHARE_KEEP) {
            return Ok(kept.items);
        }
        let reply = self.share_get("getList.php")?;
        let answer: Value = serde_json::from_slice(&reply.body).map_err(|err| err.to_string())?;
        let items: Vec<Item> = answer["list"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|entry| {
                let rid = match &entry["rid"] {
                    Value::Number(number) => number.to_string(),
                    Value::String(text) => text.clone(),
                    _ => return None,
                };
                let modes: Vec<String> = entry["modes"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|mode| {
                        let channels = &mode["dmxfootprint"];
                        format!(
                            "{} ch",
                            channels.as_u64().map_or_else(
                                || channels.as_str().unwrap_or("?").to_owned(),
                                |count| count.to_string(),
                            )
                        )
                    })
                    .collect();
                let by_maker = entry["uploader"].as_str() == Some("Manuf.");
                let revision = entry["revision"].as_str().unwrap_or("").trim();
                let mut about = Vec::new();
                if !revision.is_empty() {
                    about.push(revision.to_owned());
                }
                if !modes.is_empty() {
                    about.push(modes.join(", "));
                }
                Some(Item {
                    maker: entry["manufacturer"].as_str()?.trim().to_owned(),
                    model: entry["fixture"].as_str()?.trim().to_owned(),
                    about: about.join(" · "),
                    by_maker,
                    types: Vec::new(),
                    id: rid,
                })
            })
            .collect();
        self.keep("gdtf-share.json", &items);
        Ok(items)
    }

    /// Fixtures whose maker and name hold every word of `query`: GDTF Share files from the
    /// makers first, then the Open Fixture Library, then QLC+, then GDTF Share files from users.
    /// GDTF Share is searched only when an account is kept. Gives the first [`MOST`] and how many in all.
    #[must_use]
    pub fn search(&self, query: &str) -> Found {
        let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
        if words.is_empty() {
            return Found::default();
        }
        let lists = self.lists();
        let all = in_order(&lists, |item| holds_every_word(item, &words));
        let mut errors = lists.errors;
        // Nothing with every word ("beamz led bar"): what the first word finds, often the
        // maker's other fixtures, rather than nothing (Zyad, 21 Dec).
        if all.is_empty() && words.len() > 1 {
            let fewer = self.search(&words[0]);
            if !fewer.hits.is_empty() {
                errors.extend(fewer.errors);
                let note = format!(
                    "Nothing called \"{}\": these match \"{}\"",
                    query.trim(),
                    words[0]
                );
                errors.insert(0, note);
                return Found { errors, ..fewer };
            }
        }
        found(all, MOST, errors)
    }

    /// Every brand or every type of light with how many fixtures it has, A to Z (Zyad,
    /// 24 Dec: find your own fixture by brand or type).
    #[must_use]
    pub fn groups(&self, by: Grouping) -> (Vec<Group>, Vec<String>) {
        let lists = self.lists();
        let mut counts: std::collections::BTreeMap<String, Group> = Default::default();
        for hit in in_order(&lists, |_| true) {
            for name in group_names(&hit.maker, &hit.types, by) {
                counts
                    .entry(name.to_lowercase())
                    .or_insert_with(|| Group {
                        name: name.clone(),
                        fixtures: 0,
                    })
                    .fixtures += 1;
            }
        }
        (counts.into_values().collect(), lists.errors)
    }

    /// Every fixture of one brand or type, in the same order as a search, with no limit
    /// (Zyad, 24 Dec: "just all the fixtures of every brand").
    #[must_use]
    pub fn group(&self, by: Grouping, name: &str) -> Found {
        let lists = self.lists();
        let all = in_order(&lists, |item| {
            group_names(&item.maker, &item.types, by)
                .iter()
                .any(|group| group.eq_ignore_ascii_case(name))
        });
        found(all, usize::MAX, lists.errors)
    }

    /// GDTF Share's list (only with an account), the Open Fixture Library's and QLC+'s, and
    /// what could not be reached.
    fn lists(&self) -> Lists {
        let mut errors = Vec::new();
        let mut share = Vec::new();
        if account(&self.data).is_some() {
            match self.share_list() {
                Ok(items) => share = items,
                Err(err) => errors.push(format!("GDTF Share: {err}")),
            }
        }
        let mut or_none = |list: Result<Vec<Item>, String>| {
            list.unwrap_or_else(|err| {
                errors.push(err);
                Vec::new()
            })
        };
        let ofl = or_none(self.ofl_list());
        let qlc = or_none(self.qlc_list());
        Lists {
            share,
            ofl,
            qlc,
            errors,
        }
    }

    /// Downloads a fixture file.
    ///
    /// # Errors
    /// It could not be reached or downloaded.
    pub fn fetch(&self, hit: &Hit) -> Result<Fetched, String> {
        match hit.source {
            Source::Ofl => {
                let reply = self
                    .web
                    .get(&format!("{OFL_RAW}{}.json", hit.id), None)
                    .map_err(|err| format!("could not reach the Open Fixture Library: {err}"))?;
                if reply.status != 200 {
                    return Err(format!(
                        "the Open Fixture Library answered {}",
                        reply.status
                    ));
                }
                String::from_utf8(reply.body)
                    .map(Fetched::Ofl)
                    .map_err(|err| err.to_string())
            }
            Source::GdtfShare => {
                let reply = self.share_get(&format!("downloadFile.php?rid={}", hit.id))?;
                Ok(Fetched::Gdtf(reply.body))
            }
            Source::Qlc => self.qlc_fetch(&hit.id).map(Fetched::Qlc),
        }
    }
}

/// The fixture lists of every library, and what could not be reached.
struct Lists {
    share: Vec<Item>,
    ofl: Vec<Item>,
    qlc: Vec<Item>,
    errors: Vec<String>,
}

/// The items that pass `keep`: GDTF Share files from the makers first, then the Open
/// Fixture Library, then QLC+, then GDTF Share files from users. A QLC+ fixture that the
/// Open Fixture Library has too (same maker and model) shows once, from the Open Fixture
/// Library.
fn in_order(lists: &Lists, keep: impl Fn(&Item) -> bool) -> Vec<Hit> {
    let in_ofl: std::collections::HashSet<String> = lists.ofl.iter().map(same_fixture).collect();
    let makers_files = lists
        .share
        .iter()
        .filter(|item| item.by_maker)
        .map(|item| (Source::GdtfShare, item));
    let library = lists.ofl.iter().map(|item| (Source::Ofl, item));
    let qlc = lists
        .qlc
        .iter()
        .filter(|item| !in_ofl.contains(&same_fixture(item)))
        .map(|item| (Source::Qlc, item));
    let users_files = lists
        .share
        .iter()
        .filter(|item| !item.by_maker)
        .map(|item| (Source::GdtfShare, item));
    makers_files
        .chain(library)
        .chain(qlc)
        .chain(users_files)
        .filter(|(_, item)| keep(item))
        .map(|(source, item)| Hit {
            source,
            maker: item.maker.clone(),
            model: item.model.clone(),
            about: item.about.clone(),
            by_maker: item.by_maker,
            types: item.types.clone(),
            id: item.id.clone(),
        })
        .collect()
}

/// What makes two libraries' fixtures the same one: the maker and the model, in letters
/// and digits only, so "American DJ" "Vizi Beam 5R" matches "American-DJ" "Vizi Beam 5R".
fn same_fixture(item: &Item) -> String {
    format!("{} {}", item.maker, item.model)
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .collect::<String>()
        .to_lowercase()
}

/// The brand or the types of light a fixture is listed under.
fn group_names(maker: &str, types: &[String], by: Grouping) -> Vec<String> {
    match by {
        Grouping::Brand => vec![maker.to_owned()],
        Grouping::Type => types.to_vec(),
    }
}

/// The fixtures in the Open Fixture Library's files: `<folder>/fixtures/<maker>/<key>.json`,
/// with the makers' names from `fixtures/manufacturers.json`.
fn ofl_items(files: &[(String, Vec<u8>)]) -> Vec<Item> {
    let makers: Value = files
        .iter()
        .find(|(path, _)| path.ends_with("/fixtures/manufacturers.json"))
        .and_then(|(_, body)| serde_json::from_slice(body).ok())
        .unwrap_or_default();
    files
        .iter()
        .filter_map(|(path, body)| {
            let (_, id) = path.split_once("/fixtures/")?;
            let (maker, key) = id.strip_suffix(".json")?.split_once('/')?;
            if key.contains('/') {
                return None;
            }
            let fixture: Value = serde_json::from_slice(body).ok()?;
            let types = fixture["categories"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|category| category.as_str().map(str::to_owned))
                .collect();
            Some(Item {
                maker: makers[maker]["name"].as_str().unwrap_or(maker).to_owned(),
                model: fixture["name"]
                    .as_str()
                    .map_or_else(|| words(key), str::to_owned),
                about: String::new(),
                by_maker: false,
                types,
                id: format!("{maker}/{key}"),
            })
        })
        .collect()
}

/// The first `most` of `all`, with how many there were.
fn found(mut all: Vec<Hit>, most: usize, errors: Vec<String>) -> Found {
    let total = all.len();
    all.truncate(most);
    Found {
        hits: all,
        total,
        errors,
    }
}

/// Whether every word typed is in the maker, the name or the file name. A word starts a
/// word there, so "robe" finds Robe and not strobes. A word with a digit may also sit inside
/// one, so "144" finds the LCB144.
fn holds_every_word(item: &Item, words: &[String]) -> bool {
    let text = format!("{} {} {}", item.maker, item.model, item.id).to_lowercase();
    let parts: Vec<&str> = text
        .split(|c: char| !c.is_alphanumeric())
        .filter(|part| !part.is_empty())
        .collect();
    let joined: String = parts.concat();
    words.iter().all(|word| {
        parts.iter().any(|part| part.starts_with(word.as_str()))
            || (word.chars().any(|c| c.is_ascii_digit()) && joined.contains(word.as_str()))
    })
}

/// `"flat-pro-18"` → `"Flat Pro 18"`.
fn words(key: &str) -> String {
    key.split('-')
        .filter(|word| !word.is_empty())
        .map(|word| {
            let mut chars = word.chars();
            chars.next().map_or_else(String::new, |first| {
                first.to_uppercase().chain(chars).collect()
            })
        })
        .collect::<Vec<_>>()
        .join(" ")
}

mod qlc;

#[cfg(test)]
#[path = "../../tests/online/fixture_finder.rs"]
mod tests;
