//! Reporting a file of the library that breaks its rules, and those rules: from Studio too,
//! as the Microsoft Store asks of apps that show other people's files (policy 11.12).

use eframe::egui::{RichText, Ui};
use lc_engine::{tr, trf};
use serde_json::{Value, json};

use super::{Job, encode, text};
use crate::App;
use lc_widgets::theme::{self, BRAND, PROG, card};

/// The file somebody is about to report, until they are sure.
pub(super) struct Report {
    id: String,
    name: String,
}

impl Report {
    pub(super) fn of(item: &Value) -> Self {
        Self {
            id: text(item, "id"),
            name: text(item, "name"),
        }
    }
}

/// Whether `user` can report this file: not an example, and not their own.
pub(super) fn can_report(item: &Value, user: Option<&str>) -> bool {
    let is_example = item.get("seed").and_then(Value::as_bool).unwrap_or(false);
    let is_own = item
        .get("owners")
        .and_then(Value::as_array)
        .is_some_and(|owners| owners.iter().any(|owner| owner.as_str() == user));
    !is_example && !(user.is_some() && is_own)
}

/// The library rules on the website, in Studio's language.
fn rules_address(server: &str, language: &str) -> String {
    let folder = if language == "nl" { "/nl" } else { "" };
    format!("{server}{folder}/legal/library-rules.html")
}

impl App {
    /// The link to the rules everybody who shares agrees to.
    pub(super) fn library_rules_link(&mut self, ui: &mut Ui) {
        if ui.link(tr("Library rules")).clicked() {
            let address = rules_address(&crate::studio::profile::server(), lc_engine::lang());
            if let Err(error) = lc_io::profile::open_page(&address) {
                self.sui.library.error = error;
            }
        }
    }

    /// Asks whether to report the picked file; the library wants to know who reports, so
    /// somebody who isn't signed in gets the sign-in first.
    pub(super) fn report_question(&mut self, ui: &mut Ui) {
        let Some(report) = &self.sui.library.report else {
            return;
        };
        let (id, name) = (report.id.clone(), report.name.clone());
        let signed_in = self.profile().is_some();
        card(ui, |ui| {
            let question = trf("Report \"{}\"?", &[&name]);
            ui.label(RichText::new(question).strong().color(BRAND));
            ui.label(theme::dim(tr(
                "For a file that breaks the library rules. It is hidden when a few people report it, until someone looks. Nobody sees who reported it.",
            )));
            if !signed_in {
                ui.label(tr("Sign in first: each person can report a file once."));
                self.profile_panel(ui);
            }
            ui.horizontal(|ui| {
                let send = RichText::new(tr("Report")).color(PROG);
                if signed_in && ui.button(send).clicked() {
                    self.send_report(&id);
                }
                if ui.button(tr("Cancel")).clicked() {
                    self.sui.library.report = None;
                }
            });
        });
    }

    fn send_report(&mut self, id: &str) {
        self.sui.library.report = None;
        let path = format!("/api/library/{}/report", encode(id));
        self.library_call(Job::Reported, move |library| {
            library.post(&path, &json!({}))
        });
    }
}

#[cfg(test)]
#[path = "../../../tests/studio/library/report.rs"]
mod tests;
