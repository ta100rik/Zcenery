//! Writing a show as `.zhow` text, and safe file names.

use serde::Serialize;

use crate::{FORMAT, Show, VERSION};

#[derive(Serialize)]
pub(super) struct File<'a> {
    format: &'a str,
    version: u32,
    /// The Zcenery that saved it ([`crate::APP_VERSION`]).
    made_with: &'a str,
    #[serde(flatten)]
    show: &'a Show,
}

/// Keeps a show name safe as a file name: letters, digits, space, - and _, at most 40.
#[must_use]
pub fn clean_name(name: &str) -> String {
    let name = name.trim();
    let name = name.strip_suffix(".zhow").unwrap_or(name);
    let name = name.strip_suffix(".zcene").unwrap_or(name);
    name.chars()
        .filter(|letter| letter.is_alphanumeric() || matches!(letter, ' ' | '-' | '_'))
        .take(40)
        .collect::<String>()
        .trim()
        .to_owned()
}

impl Show {
    /// The show as `.zhow` text.
    #[must_use]
    pub fn to_json(&self) -> String {
        serde_json::to_string(&File {
            format: FORMAT,
            version: VERSION,
            made_with: crate::APP_VERSION,
            show: self,
        })
        .unwrap_or_default()
    }
}

/// Current time as an ISO 8601 UTC text, for the `saved` field.
#[must_use]
pub fn iso_now() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    let days = i64::try_from(secs / 86_400).unwrap_or(0);
    let rem = secs % 86_400;
    // Civil date from days since 1970-01-01 (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{y:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    )
}
