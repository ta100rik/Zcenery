//! Makes the catalogue of real fixtures (D98) from an Open Fixture Library checkout:
//!
//! ```sh
//! git clone --depth 1 https://github.com/OpenLightingProject/open-fixture-library /tmp/ofl
//! cargo run -p lc-model --example ofl_index -- /tmp/ofl \
//!   apps/web/site/assets/ofl.json
//! ```
//!
//! That one file is used by the console and Studio.

use std::fs;
use std::path::Path;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (Some(root), outs) = (args.get(1), args.get(2..).unwrap_or_default()) else {
        eprintln!("ofl_index <open-fixture-library checkout> <out.json>…");
        std::process::exit(2);
    };
    let dir = Path::new(root).join("fixtures");
    let makers: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(dir.join("manufacturers.json")).unwrap_or_default(),
    )
    .unwrap_or_default();
    let mut all = vec![];
    let mut makers_dirs: Vec<_> = fs::read_dir(&dir)
        .expect("fixtures folder")
        .flatten()
        .filter(|entry| entry.path().is_dir())
        .collect();
    makers_dirs.sort_by_key(std::fs::DirEntry::file_name);
    for maker_dir in makers_dirs {
        let mk = maker_dir.file_name().to_string_lossy().into_owned();
        let name = makers
            .pointer(&format!("/{mk}/name"))
            .and_then(|value| value.as_str())
            .unwrap_or(&mk)
            .to_owned();
        let mut files: Vec<_> = fs::read_dir(maker_dir.path())
            .expect("maker folder")
            .flatten()
            .collect();
        files.sort_by_key(std::fs::DirEntry::file_name);
        for file in files {
            let path = file.path();
            if path.extension().and_then(|extension| extension.to_str()) != Some("json") {
                continue;
            }
            let read = |path: &Path| {
                serde_json::from_str::<serde_json::Value>(&fs::read_to_string(path).ok()?).ok()
            };
            let Some(mut j) = read(&path) else {
                continue;
            };
            // The same lamp under another brand (D159): its own name, the other's channels.
            // A renamed fixture is in under its new name already.
            if j["reason"] == "SameAsDifferentBrand"
                && let Some(to) = j["redirectTo"].as_str()
                && let Some(mut target) = read(&dir.join(format!("{to}.json")))
            {
                target["name"] = j["name"].clone();
                j = target;
            }
            let key = format!(
                "{mk}/{}",
                path.file_stem().unwrap_or_default().to_string_lossy()
            );
            if let Some(real) = lc_model::open_fixture_library::read_fixture(&j, &name, &key) {
                all.push(real);
            }
        }
    }
    let makers_n = all
        .iter()
        .map(|real| real.brand.as_str())
        .collect::<std::collections::BTreeSet<_>>()
        .len();
    let body = serde_json::json!({
        "source": "Open Fixture Library (https://open-fixture-library.org), MIT licence, © Florian Edelmann, Felix Edelmann and contributors",
        "made": std::env::var("OFL_DATE").unwrap_or_default(),
        "fixtures": all,
    });
    let text = serde_json::to_string(&body).expect("json");
    let n = body["fixtures"].as_array().map_or(0, Vec::len);
    for out in outs {
        fs::write(out, &text).expect("write");
        println!("{n} fixtures from {makers_n} brands → {out}");
    }
}
