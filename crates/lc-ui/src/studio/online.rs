//! Library › Find fixtures online (Zyad picked it, 20 Dec): search the Open Fixture Library
//! and, with the user's own free account, GDTF Share; one click adds the fixture to the show
//! like an imported file. Studio only: the console stays offline.

use std::sync::{Arc, mpsc};

use eframe::egui::{self, RichText, Ui};
use lc_engine::{Engine, tr, trf};
use lc_io::online::{self, Fetched, Found, Group, Grouping, Hit, Online, Source};

use crate::App;
use lc_widgets::theme::{self, AMBER, BRAND, CUE, DIM};

mod browse;

enum Done {
    Found(Found),
    Groups(Grouping, Vec<Group>, Vec<String>),
    Got(Hit, Result<Fetched, String>),
    SignedIn(Result<(), String>),
}

#[derive(Default)]
pub(crate) struct OnlineUi {
    online: Option<Arc<Online>>,
    query: String,
    hits: Vec<Hit>,
    /// How many matched in all: more than `hits` when only the first are shown.
    total: usize,
    /// Browsing by brand or by type of light (Zyad, 24 Dec), and what that lists once it
    /// was listed.
    grouping: Option<Grouping>,
    groups: Vec<Group>,
    /// The grouping last asked for, so a list that failed is not asked for again every
    /// frame; switching asks again.
    asked: Option<Grouping>,
    /// The brand or type whose fixtures are shown, when one was picked.
    picked: Option<String>,
    /// What could not be searched, or the last download that went wrong.
    errors: Vec<String>,
    /// Searching, signing in or downloading.
    busy: Option<String>,
    searched: bool,
    user: String,
    password: String,
    /// The fixtures added in this window, to mark their rows.
    added: Vec<(Source, String, String)>,
    channel: Option<(mpsc::Sender<Done>, mpsc::Receiver<Done>)>,
    /// Search as soon as the window opens (from the library's search box).
    start: bool,
}

impl App {
    /// Opens Find fixtures online and searches for `query` straight away (Zyad, 21 Dec:
    /// the library is right there when adding a fixture).
    pub(crate) fn search_online_for(&mut self, query: &str) {
        self.sui.online.query = query.trim().to_owned();
        self.sui.online.start = !self.sui.online.query.is_empty();
        self.open_dialog(crate::Dialog::Online);
    }
}

impl OnlineUi {
    fn send(&mut self) -> mpsc::Sender<Done> {
        self.channel.get_or_insert_with(mpsc::channel).0.clone()
    }

    /// Whether this found fixture is in the show's library already.
    fn is_added(&self, hit: &Hit) -> bool {
        let key = (hit.source, hit.maker.clone(), hit.model.clone());
        self.added.contains(&key)
    }
}

/// One found fixture in the column. The button sits on the right first, then the name is
/// truncated in what is left, so a row never pushes the column wider. True when Add was
/// pressed.
fn column_hit(ui: &mut Ui, hit: &Hit, state: &OnlineUi) -> bool {
    let row = egui::vec2(ui.available_width(), 40.0);
    let right = egui::Layout::right_to_left(egui::Align::Center);
    let mut add_pressed = false;
    ui.allocate_ui_with_layout(row, right, |ui| {
        if state.is_added(hit) {
            ui.label(RichText::new(tr("Added")).color(BRAND));
        } else {
            let source = match hit.source {
                Source::Ofl => tr("Open Fixture Library"),
                Source::GdtfShare => tr("GDTF Share"),
                Source::Qlc => tr("QLC+"),
            };
            add_pressed = ui
                .add_enabled(state.busy.is_none(), egui::Button::new(tr("Add")))
                .on_hover_text(source)
                .clicked();
        }
        ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
            ui.add(egui::Label::new(RichText::new(&hit.model).strong()).truncate());
            ui.add(egui::Label::new(RichText::new(&hit.maker).small().color(DIM)).truncate());
        });
    });
    add_pressed
}

impl App {
    fn online(&mut self) -> Arc<Online> {
        let root = self.store.root().to_owned();
        self.sui
            .online
            .online
            .get_or_insert_with(|| Arc::new(Online::new(&root)))
            .clone()
    }

    /// Runs `work` away from the window and wakes it when done.
    fn online_job(
        &mut self,
        ctx: &egui::Context,
        what: String,
        work: impl FnOnce(&Online) -> Done + Send + 'static,
    ) {
        let online = self.online();
        let send = self.sui.online.send();
        let ctx = ctx.clone();
        self.sui.online.busy = Some(what);
        std::thread::spawn(move || {
            let _ = send.send(work(&online));
            ctx.request_repaint();
        });
    }

    fn online_done(&mut self, engine: &mut Engine) {
        let Some((_, receive)) = &self.sui.online.channel else {
            return;
        };
        let done: Vec<Done> = receive.try_iter().collect();
        for done in done {
            self.sui.online.busy = None;
            match done {
                Done::Found(found) => {
                    self.sui.online.hits = found.hits;
                    self.sui.online.total = found.total;
                    self.sui.online.errors = found.errors;
                    self.sui.online.searched = true;
                }
                Done::Groups(grouping, groups, errors) => {
                    if self.sui.online.grouping() == grouping {
                        self.sui.online.groups = groups;
                    }
                    self.sui.online.errors = errors;
                }
                Done::SignedIn(Ok(())) => {
                    self.sui.online.password.clear();
                    self.sui.online.errors.clear();
                }
                Done::SignedIn(Err(err)) => {
                    self.sui.online.errors = vec![err];
                }
                Done::Got(hit, Ok(fetched)) => self.add_fetched(engine, &hit, fetched),
                Done::Got(hit, Err(err)) => {
                    self.sui.online.errors = vec![format!("{} {}: {err}", hit.maker, hit.model)];
                }
            }
        }
    }

    /// Adds a GDTF or QLC+ fixture once its file was read; Some when it was added.
    fn add_read(
        &mut self,
        engine: &mut Engine,
        hit: &Hit,
        read: Result<lc_model::CatalogueFixture, String>,
    ) -> Option<String> {
        match read {
            Ok(real) => {
                self.add_real_fixture(engine, real);
                Some(String::new())
            }
            Err(err) => {
                self.sui.online.errors = vec![format!("{} {}: {err}", hit.maker, hit.model)];
                None
            }
        }
    }

    fn add_fetched(&mut self, engine: &mut Engine, hit: &Hit, fetched: Fetched) {
        let added = match fetched {
            Fetched::Ofl(text) => engine.import_ofl(&text).inspect(|key| {
                self.add_type.clone_from(key);
            }),
            Fetched::Gdtf(bytes) => self.add_read(engine, hit, lc_model::gdtf::read(&bytes)),
            Fetched::Qlc(text) => self.add_read(engine, hit, lc_model::qlc::read(&text)),
        };
        if added.is_some() {
            self.sui
                .online
                .added
                .push((hit.source, hit.maker.clone(), hit.model.clone()));
        }
    }

    /// Library › Find fixtures online.
    pub(crate) fn online_ui(&mut self, ui: &mut Ui, engine: &mut Engine) {
        self.online_done(engine);
        self.head(ui, tr("Find fixtures online"));
        ui.label(theme::dim(tr(
            "Searches the Open Fixture Library and QLC+, and when you're signed in, GDTF Share. A fixture you add comes with its real channels and shows first under Real fixtures.",
        )));
        ui.add_space(6.0);
        let ctx = ui.ctx().clone();
        let busy = self.sui.online.busy.is_some();
        let mut search = false;
        ui.horizontal(|ui| {
            let field = ui.add(
                egui::TextEdit::singleline(&mut self.sui.online.query)
                    .hint_text(tr("Maker and model, like: robe spiider"))
                    .desired_width(380.0),
            );
            search = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            search |= std::mem::take(&mut self.sui.online.start);
            search |= ui
                .add_enabled(
                    !busy,
                    egui::Button::new(RichText::new(tr("Search online")).strong().color(CUE)),
                )
                .clicked();
        });
        if search && !busy && !self.sui.online.query.trim().is_empty() {
            self.search_online(&ctx);
        }
        if let Some(what) = &self.sui.online.busy {
            ui.horizontal(|ui| {
                ui.spinner();
                // Cut short, not wider: a long fixture name while it downloads pushed the
                // column wider (Zyad's test, 24 Dec).
                ui.add(egui::Label::new(theme::dim(what.as_str())).truncate());
            });
        }
        for error in &self.sui.online.errors {
            ui.label(RichText::new(error).color(AMBER));
        }
        self.online_hits(ui, &ctx);
        ui.add_space(10.0);
        ui.separator();
        self.share_account(ui, &ctx);
    }

    fn online_hits(&mut self, ui: &mut Ui, ctx: &egui::Context) {
        if self.sui.online.searched && self.sui.online.hits.is_empty() {
            ui.label(RichText::new(tr("Nothing found online")).color(DIM));
            return;
        }
        if self.sui.online.hits.is_empty() {
            return;
        }
        how_many_shown(ui, &self.sui.online);
        let busy = self.sui.online.busy.is_some();
        let mut get = None;
        egui::ScrollArea::vertical()
            .max_height(340.0)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                for (n, hit) in self.sui.online.hits.iter().enumerate() {
                    let from = match (hit.source, hit.by_maker) {
                        (Source::Ofl, _) => tr("Open Fixture Library"),
                        (Source::GdtfShare, true) => tr("GDTF Share, by the maker"),
                        (Source::GdtfShare, false) => tr("GDTF Share, by a user"),
                        (Source::Qlc, _) => tr("QLC+"),
                    };
                    let done = self.sui.online.is_added(hit);
                    let fill = if n % 2 == 0 {
                        egui::Color32::from_white_alpha(6)
                    } else {
                        egui::Color32::TRANSPARENT
                    };
                    egui::Frame::new()
                        .fill(fill)
                        .inner_margin(egui::Margin::symmetric(6, 4))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.set_width(ui.available_width() - 90.0);
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new(&hit.model).strong());
                                        ui.label(RichText::new(&hit.maker).color(DIM));
                                    });
                                    let mut line = from.to_owned();
                                    if !hit.about.is_empty() {
                                        line = format!("{line} · {}", hit.about);
                                    }
                                    ui.label(RichText::new(line).small().color(DIM));
                                });
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        ui.add_space(6.0);
                                        if done {
                                            ui.label(RichText::new(tr("Added")).color(BRAND));
                                        } else if ui
                                            .add_enabled(!busy, egui::Button::new(tr("Add")))
                                            .clicked()
                                        {
                                            get = Some(hit.clone());
                                        }
                                    },
                                );
                            });
                        });
                }
            });
        if let Some(hit) = get {
            self.download_fixture(ctx, hit);
        }
    }

    /// The left column's Online mode (Zyad, 21 Dec): the same search as Find fixtures
    /// online, in the column, with what it finds and an Add on each. `search_now` starts
    /// the search without a press.
    pub(crate) fn online_column(
        &mut self,
        ui: &mut Ui,
        engine: &mut Engine,
        query: &str,
        search_now: bool,
    ) {
        self.online_done(engine);
        let ctx = ui.ctx().clone();
        let query = query.trim();
        let is_busy = self.sui.online.busy.is_some();
        let can_search = !is_busy && !query.is_empty();
        let enter_on_a_new_query =
            ui.input(|input| input.key_pressed(egui::Key::Enter)) && self.sui.online.query != query;
        let search = RichText::new(tr("Search online")).strong().color(CUE);
        let pressed = ui
            .add_enabled(can_search, egui::Button::new(search))
            .clicked();
        if (pressed || search_now || enter_on_a_new_query) && can_search {
            query.clone_into(&mut self.sui.online.query);
            self.sui.online.picked = None;
            self.search_online(&ctx);
        }
        self.sign_in_link(ui);
        if query.is_empty() && self.sui.online.picked.is_none() {
            ui.label(theme::dim(tr(
                "Type a maker and model above, like: beamz led bar. Or browse:",
            )));
            self.online_column_state(ui);
            self.browse(ui, &ctx);
            qlc_credit(ui);
            return;
        }
        self.back_to_browsing(ui);
        self.online_column_state(ui);
        how_many_shown(ui, &self.sui.online);
        if let Some(hit) = self.online_column_hits(ui) {
            self.download_fixture(&ctx, hit);
        }
        qlc_credit(ui);
        if is_busy {
            ctx.request_repaint_after(std::time::Duration::from_millis(200));
        }
    }

    /// What runs now, what went wrong, and "nothing found".
    fn online_column_state(&self, ui: &mut Ui) {
        let state = &self.sui.online;
        if let Some(what) = &state.busy {
            ui.horizontal(|ui| {
                ui.spinner();
                // Cut short, not wider: a long fixture name while it downloads pushed the
                // column wider (Zyad's test, 24 Dec).
                ui.add(egui::Label::new(theme::dim(what.as_str())).truncate());
            });
        }
        for error in &state.errors {
            ui.label(RichText::new(error).small().color(AMBER));
        }
        if state.searched && state.hits.is_empty() {
            ui.label(RichText::new(tr("Nothing found online")).color(DIM));
        }
    }

    /// The fixtures found, one row each. Gives the one whose Add was pressed.
    fn online_column_hits(&self, ui: &mut Ui) -> Option<Hit> {
        let state = &self.sui.online;
        let mut to_add = None;
        egui::ScrollArea::vertical()
            .id_salt("online-column")
            .auto_shrink([true, false])
            .max_height(ui.available_height() - 40.0)
            .show(ui, |ui| {
                for hit in &state.hits {
                    if column_hit(ui, hit, state) {
                        to_add = Some(hit.clone());
                    }
                    ui.separator();
                }
            });
        to_add
    }

    /// While nobody is signed in to GDTF Share: says that only the Open Fixture Library is
    /// searched, so fewer fixtures show, and opens the sign-in (Zyad, 24 Dec: not every
    /// fixture showed).
    fn sign_in_link(&mut self, ui: &mut Ui) {
        if online::share_user(self.store.root()).is_some() {
            return;
        }
        ui.label(RichText::new(tr(
            "The Open Fixture Library and QLC+ are searched. GDTF Share has more fixtures, with a free account:",
        ))
        .small()
        .color(AMBER));
        let sign_in = RichText::new(tr("Sign in to GDTF Share…")).color(CUE);
        if ui.add(egui::Button::new(sign_in).frame(false)).clicked() {
            self.open_dialog(crate::Dialog::Online);
        }
    }

    /// Searches for the query that is in the state, away from the window.
    fn search_online(&mut self, ctx: &egui::Context) {
        let query = self.sui.online.query.clone();
        self.online_job(ctx, tr("Searching…").into(), move |online| {
            Done::Found(online.search(&query))
        });
    }

    /// Downloads a found fixture, away from the window.
    fn download_fixture(&mut self, ctx: &egui::Context, hit: Hit) {
        let what = trf(
            "Downloading {}…",
            &[&format!("{} {}", hit.maker, hit.model)],
        );
        self.online_job(ctx, what, move |online| {
            let fetched = online.fetch(&hit);
            Done::Got(hit, fetched)
        });
    }

    fn share_account(&mut self, ui: &mut Ui, ctx: &egui::Context) {
        ui.label(RichText::new(tr("GDTF Share account")).strong());
        let root = self.store.root().to_owned();
        if let Some(user) = online::share_user(&root) {
            ui.horizontal(|ui| {
                ui.label(theme::dim(trf("Signed in as {}", &[&user])));
                if ui.button(tr("Sign out")).clicked() {
                    online::share_sign_out(&root);
                    self.sui
                        .online
                        .hits
                        .retain(|hit| hit.source != Source::GdtfShare);
                }
            });
        } else {
            ui.label(theme::dim(tr(
                "GDTF Share has the makers' own fixture files. Sign in with your own free account from gdtf-share.com; Studio keeps it on this computer only.",
            )));
            let busy = self.sui.online.busy.is_some();
            let mut sign_in = false;
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.sui.online.user)
                        .hint_text(tr("User name"))
                        .desired_width(180.0),
                );
                let field = ui.add(
                    egui::TextEdit::singleline(&mut self.sui.online.password)
                        .password(true)
                        .hint_text(tr("Password"))
                        .desired_width(180.0),
                );
                sign_in = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                sign_in |= ui
                    .add_enabled(!busy, egui::Button::new(tr("Sign in")))
                    .clicked();
            });
            let filled =
                !self.sui.online.user.trim().is_empty() && !self.sui.online.password.is_empty();
            if sign_in && filled && !busy {
                let (user, password) = (
                    self.sui.online.user.clone(),
                    self.sui.online.password.clone(),
                );
                self.online_job(ctx, tr("Signing in…").into(), move |online| {
                    Done::SignedIn(online.share_sign_in(&user, &password))
                });
            }
        }
        ui.add_space(4.0);
        ui.label(RichText::new(tr("Powered by GDTF")).small().color(DIM));
        qlc_credit(ui);
    }
}

/// "60 of 312 shown" when there were more than fit, so nobody thinks that is all.
fn how_many_shown(ui: &mut Ui, state: &OnlineUi) {
    if state.total > state.hits.len() {
        ui.label(theme::dim(trf(
            "{} of {} shown: type more to find fewer",
            &[&state.hits.len(), &state.total],
        )));
    }
}

/// The credit QLC+ is owed for its fixture library (Apache License 2.0).
fn qlc_credit(ui: &mut Ui) {
    ui.hyperlink_to(
        RichText::new(tr("Fixtures from QLC+ (qlcplus.org), Apache License 2.0"))
            .small()
            .color(DIM),
        "https://www.qlcplus.org",
    );
}
