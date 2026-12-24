//! Fixtures found on a DMX line with RDM (D211): who they are, where they listen, which
//! ones the show has, which share channels; patch the new ones, move a clashing one.

use eframe::egui::{self, RichText, Ui};
use lc_engine::rdm::{Found, State};
use lc_engine::{Engine, tr, trf};
use lc_io::lock;
use lc_widgets::theme::{AMBER, BRAND, CUE, DIM, PROG, btn, dim, mono};

use crate::App;
use crate::shell::views::Dialog;

/// The fixtures that answered on one DMX line.
struct Line<'a> {
    found: &'a [Found],
    universe: u16,
}

impl Line<'_> {
    /// The first address where `found[index]` fits without touching the other fixtures on
    /// the line or anything the show has in that universe.
    fn free_address(&self, engine: &Engine, index: usize) -> Option<u16> {
        let fixture = &self.found[index];
        let channels = fixture.footprint.max(1);
        (1..=513 - channels).find(|&address| {
            let is_free_on_the_line = self.found.iter().enumerate().all(|(at, other)| {
                at == index
                    || other.address == 0
                    || address + channels <= other.address
                    || other.address + other.footprint.max(1) <= address
            });
            // The show's own fixtures at this fixture's old address are this fixture.
            is_free_on_the_line
                && engine
                    .show
                    .clash(None, self.universe, address, channels)
                    .is_none_or(|in_show| in_show.addr == fixture.address)
        })
    }

    /// "2.017", or a dash for a fixture without an address.
    fn address_text(&self, fixture: &Found) -> String {
        if fixture.address == 0 {
            "—".to_owned()
        } else {
            format!("{}.{:03}", self.universe, fixture.address)
        }
    }
}

impl App {
    /// Starts looking for fixtures on `output`'s line.
    pub(crate) fn start_rdm(&mut self, output: lc_io::UsbOut) {
        let scan = lc_io::rdm::start_scan(&self.io, &output);
        self.rdm = Some((output, scan));
        self.open_dialog(Dialog::Rdm);
    }

    pub(crate) fn rdm_ui(&mut self, ui: &mut Ui, engine: &mut Engine) {
        self.head(ui, tr("Fixtures on the DMX line"));
        let Some((output, scan)) = self.rdm.clone() else {
            return;
        };
        let (universe, asked, result) = {
            let scan = lock(&scan);
            (scan.universe, scan.done, scan.result.clone())
        };
        ui.label(dim(trf(
            "{} on universe {}, asked with RDM",
            &[&output.port, &universe],
        )));
        ui.add_space(8.0);
        let found = match result {
            None => return still_looking(ui, asked),
            Some(Err(problem)) => return self.scan_failed(ui, &problem, output),
            Some(Ok(found)) => found,
        };
        // The show's fixtures that answered get their RDM id, for the health watch (D226).
        engine.rdm_remember(&found, universe);
        if found.is_empty() {
            ui.label(tr(
                "No fixture answered. Not every fixture speaks RDM, and some splitters block it.",
            ));
        }
        let line = Line {
            found: &found,
            universe,
        };
        let states = engine.rdm_states(&found, universe);
        if let Some(index) = found_table(ui, &line, &states) {
            self.move_to_a_free_address(engine, &line, index);
        }
        ui.add_space(10.0);
        let new_fixtures = states.iter().filter(|state| **state == State::New).count();
        ui.horizontal(|ui| {
            if new_fixtures > 0 && patch_button(ui, new_fixtures).clicked() {
                self.file_msg = (engine.rdm_patch(&found, universe), false);
            }
            if btn(ui, tr("Look again"), false, BRAND).clicked() {
                self.start_rdm(output);
            }
        });
        if !self.file_msg.0.is_empty() {
            ui.label(RichText::new(&self.file_msg.0).color(CUE));
        }
    }

    fn scan_failed(&mut self, ui: &mut Ui, problem: &str, output: lc_io::UsbOut) {
        ui.label(RichText::new(problem).color(PROG));
        if btn(ui, tr("Try again"), false, BRAND).clicked() {
            self.start_rdm(output);
        }
    }

    /// Gives `found[index]` the first free address over RDM, and says where it listens now.
    fn move_to_a_free_address(&mut self, engine: &mut Engine, line: &Line, index: usize) {
        let Some((output, scan)) = &self.rdm else {
            return;
        };
        let fixture = &line.found[index];
        let Some(address) = line.free_address(engine, index) else {
            engine.warn(&trf("Universe {} is full", &[&line.universe]));
            return;
        };
        if let Err(problem) = lc_io::rdm::change_address(&self.io, output, fixture.uid, address) {
            engine.warn(&problem);
            return;
        }
        if let Some(Ok(scanned)) = lock(scan).result.as_mut() {
            scanned[index].address = address;
        }
        let place = format!("{}.{address:03}", line.universe);
        engine.say(&trf("{} now listens at {}", &[&fixture.name(), &place]));
    }
}

/// While the scan runs: how far it is.
fn still_looking(ui: &mut Ui, (asked, of): (usize, usize)) {
    ui.label(
        RichText::new(tr("Looking for fixtures…"))
            .strong()
            .color(BRAND),
    );
    if of > 0 {
        ui.label(trf("Asking fixture {} of {}", &[&(asked + 1).min(of), &of]));
    }
    ui.label(dim(tr("The lights keep their last look meanwhile.")));
    ui.ctx()
        .request_repaint_after(std::time::Duration::from_millis(100));
}

/// One row per fixture that answered. Gives the index of the one to move, when "Move it"
/// was pressed.
fn found_table(ui: &mut Ui, line: &Line, states: &[State]) -> Option<usize> {
    let mut to_move = None;
    egui::Grid::new("rdm")
        .spacing([14.0, 6.0])
        .striped(true)
        .show(ui, |ui| {
            for (index, (fixture, state)) in line.found.iter().zip(states).enumerate() {
                ui.label(RichText::new(fixture.name()).strong());
                ui.label(dim(&fixture.maker));
                ui.label(mono(line.address_text(fixture), 13.0));
                ui.label(dim(trf("{} ch", &[&fixture.footprint])));
                if state_cell(ui, line, state) {
                    to_move = Some(index);
                }
                ui.label(mono(fixture.uid_text(), 11.0).color(DIM));
                ui.end_row();
            }
        });
    to_move
}

/// What the show knows of a fixture. True when "Move it" was pressed on one that shares
/// its channels.
fn state_cell(ui: &mut Ui, line: &Line, state: &State) -> bool {
    let (text, colour) = match state {
        State::New => (tr("New").to_owned(), CUE),
        State::InShow(id) => (trf("In the show as {}", &[id]), DIM),
        State::NoAddress => (tr("No DMX address").to_owned(), DIM),
        State::Clash(other) => {
            let other = line.found[*other].name();
            return shared_channels_cell(ui, trf("Same channels as {}", &[&other]));
        }
        State::Taken(id) => {
            return shared_channels_cell(ui, trf("Same channels as {} in the show", &[id]));
        }
    };
    ui.label(RichText::new(text).color(colour));
    false
}

fn shared_channels_cell(ui: &mut Ui, text: String) -> bool {
    ui.horizontal(|ui| {
        ui.label(RichText::new(text).color(PROG));
        btn(ui, tr("Move it"), false, AMBER)
            .on_hover_text(tr("Gives this fixture the first free address, over RDM"))
            .clicked()
    })
    .inner
}

fn patch_button(ui: &mut Ui, new_fixtures: usize) -> egui::Response {
    let name = trf("Patch {} new fixtures", &[&new_fixtures]);
    btn(ui, name, false, CUE).on_hover_text(tr("Adds them to the show at their own addresses"))
}
