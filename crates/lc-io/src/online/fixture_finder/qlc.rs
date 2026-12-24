//! The QLC+ fixture library (Zyad picked it, 24 Dec: no account needed): the `.qxf` files in
//! the QLC+ repository on GitHub, Apache License 2.0. The list comes from one download of
//! the repository (about 13 MB, kept a week); a fixture is fetched on its own when added.

use super::{Item, OFL_KEEP, Online};

/// The whole QLC+ repository; only its fixture files are read.
pub(super) const QLC_DOWNLOAD: &str =
    "https://codeload.github.com/mcallegari/qlcplus/tar.gz/refs/heads/master";
/// One fixture file: this, then `<brand folder>/<file>.qxf`.
pub(super) const QLC_RAW: &str =
    "https://raw.githubusercontent.com/mcallegari/qlcplus/master/resources/fixtures/";
/// Where the list is kept.
const QLC_KEPT: &str = "qlc.json";

impl Online {
    pub(super) fn qlc_list(&self) -> Result<Vec<Item>, String> {
        if let Some(kept) = self.kept(QLC_KEPT, OFL_KEEP) {
            return Ok(kept.items);
        }
        let reach = |err: String| format!("could not reach QLC+: {err}");
        let reply = self.web.get(QLC_DOWNLOAD, None).map_err(reach)?;
        if reply.status != 200 {
            return Err(format!("QLC+ answered {}", reply.status));
        }
        let files = crate::online::tar_gz::files_where(&reply.body, |path| {
            path.contains("/resources/fixtures/") && path.ends_with(".qxf")
        })
        .map_err(reach)?;
        let items: Vec<Item> = files
            .iter()
            .filter_map(|(path, body)| item(path, body))
            .collect();
        if items.is_empty() {
            return Err("the QLC+ list was empty".into());
        }
        self.keep(QLC_KEPT, &items);
        Ok(items)
    }

    /// Downloads one `.qxf` by its place in the library.
    pub(super) fn qlc_fetch(&self, id: &str) -> Result<String, String> {
        let reply = self
            .web
            .get(&format!("{QLC_RAW}{id}"), None)
            .map_err(|err| format!("could not reach QLC+: {err}"))?;
        if reply.status != 200 {
            return Err(format!("QLC+ answered {}", reply.status));
        }
        String::from_utf8(reply.body).map_err(|err| err.to_string())
    }
}

/// A fixture of the list from its file `…/resources/fixtures/<brand folder>/<file>.qxf`.
fn item(path: &str, body: &[u8]) -> Option<Item> {
    let (_, id) = path.split_once("/resources/fixtures/")?;
    let found = lc_model::qlc::summary(std::str::from_utf8(body).ok()?)?;
    let types = if found.kind.is_empty() {
        Vec::new()
    } else {
        vec![found.kind]
    };
    Some(Item {
        maker: found.brand,
        model: found.model,
        about: String::new(),
        by_maker: false,
        types,
        id: id.to_owned(),
    })
}
