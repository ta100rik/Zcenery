//! Studio's start page (Zyad, 20 Dec: "not a pop up but just a page"): the whole window
//! below the menu, like a programming tool's welcome page. At first start it asks who you
//! are; then it offers a new show, opening one, the examples, your venues and recent shows.

use eframe::egui::{
    self, Color32, CornerRadius, Frame, ImageSource, Margin, Rect, RichText, Sense, Stroke, Ui,
    Vec2,
};
use lc_engine::{Engine, tr, trf};
use lc_model::Show;

use crate::App;
use crate::shell::store::{Place, Role};
use crate::shell::views::Dialog;
use lc_widgets::icons::{self, Icon};
use lc_widgets::theme::{self, BG, BRAND, CUE, DIM, INK, LINE, PANEL, PANEL2};

/// What a card shows in its corner.
enum Mark {
    Picture(ImageSource<'static>),
    Icon(Icon, Color32),
}

/// A card that is one big button: a picture or icon, a title and a line under it.
struct Card<'a> {
    mark: Mark,
    title: &'a str,
    line: &'a str,
}

/// The space around what is on a card.
const CARD_PAD: f32 = 18.0;

impl Card<'_> {
    fn show(self, ui: &mut Ui, size: Vec2) -> egui::Response {
        let (rect, response) = ui.allocate_exact_size(size, Sense::click());
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, self.title));
        paint_card_background(ui, rect, response.hovered());
        // A low card is a row: the mark on the left, the text beside it.
        let is_row = size.y < 110.0;
        let mark_place = mark_place(rect, is_row);
        self.paint_mark(ui, mark_place);
        self.paint_text(ui, rect, is_row.then_some(mark_place));
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    }

    fn paint_mark(&self, ui: &Ui, place: Rect) {
        match &self.mark {
            Mark::Picture(source) => icons::picture(ui, place, source.clone()),
            Mark::Icon(icon, colour) => {
                ui.painter()
                    .circle_filled(place.center(), 20.0, colour.gamma_multiply(0.14));
                icons::paint(ui, place.center(), 10.0, *icon, *colour);
            }
        }
    }

    /// The title with the line under it: beside the mark in a row, under it otherwise.
    fn paint_text(&self, ui: &Ui, card: Rect, mark_beside: Option<Rect>) {
        let painter = ui.painter_at(card);
        let left = match mark_beside {
            Some(mark) => mark.max.x + 16.0,
            None => card.min.x + CARD_PAD,
        };
        let wrap = card.max.x - CARD_PAD - left;
        let title = painter.layout(self.title.to_owned(), theme::head(17.0), INK, wrap);
        let line_font = egui::FontId::proportional(13.0);
        let line = painter.layout(self.line.to_owned(), line_font, DIM, wrap);
        let title_height = title.size().y;
        let top = match mark_beside {
            Some(_) => card.center().y - (title_height + 4.0 + line.size().y) / 2.0,
            None => card.min.y + CARD_PAD + 50.0,
        };
        painter.galley(egui::pos2(left, top), title, INK);
        painter.galley(egui::pos2(left, top + title_height + 4.0), line, DIM);
    }
}

fn paint_card_background(ui: &Ui, rect: Rect, hovered: bool) {
    let (fill, outline) = if hovered {
        (PANEL2, BRAND.gamma_multiply(0.7))
    } else {
        (PANEL, LINE)
    };
    ui.painter_at(rect).rect(
        rect,
        CornerRadius::same(12),
        fill,
        Stroke::new(1.0, outline),
        egui::StrokeKind::Inside,
    );
}

/// Where the picture or icon goes: left in the middle of a row, else the top left corner.
fn mark_place(card: Rect, is_row: bool) -> Rect {
    let size = Vec2::splat(36.0);
    if is_row {
        let centre = egui::pos2(card.min.x + CARD_PAD + 18.0, card.center().y);
        Rect::from_center_size(centre, size)
    } else {
        Rect::from_min_size(card.min + Vec2::splat(CARD_PAD), size)
    }
}

/// A section's heading.
fn section(ui: &mut Ui, text: &str) {
    ui.add_space(26.0);
    ui.label(RichText::new(text).font(theme::head(15.0)).color(DIM));
    ui.add_space(10.0);
}

/// The space between two cards.
const CARD_GAP: f32 = 14.0;

/// "19 fixtures · 3 acts on the line-up" for an example show.
fn what_is_in(show: &Show) -> String {
    let fixtures = show.fixtures.len();
    let acts = show.lineup.artists.len();
    if acts > 0 {
        trf("{} fixtures · {} acts on the line-up", &[&fixtures, &acts])
    } else {
        trf("{} fixtures", &[&fixtures])
    }
}

/// Cards in rows that fill the width: `n` per row at most.
fn columns(width: f32, n: usize, gap: f32) -> f32 {
    let n = n as f32;
    ((width - gap * (n - 1.0)) / n).max(160.0)
}

impl App {
    /// The start page is on: Studio's workspace, the start screen or the first-start role.
    pub(crate) fn start_page_on(&self) -> bool {
        self.workspace_on()
            && match self.dialog {
                Some(Dialog::Welcome) => true,
                Some(Dialog::Role) => self.settings.role.is_none(),
                _ => false,
            }
    }

    pub(crate) fn start_page(&mut self, ui: &mut Ui, engine: &mut Engine) {
        egui::CentralPanel::default()
            .frame(Frame::new().fill(BG))
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink(false)
                    .show(ui, |ui| {
                        let width = ui.available_width().min(1080.0);
                        let side = ((ui.available_width() - width) / 2.0).max(24.0);
                        ui.add_space(36.0);
                        ui.horizontal_top(|ui| {
                            ui.add_space(side);
                            ui.vertical(|ui| {
                                ui.set_max_width(width);
                                self.start_content(ui, engine, width);
                            });
                        });
                        ui.add_space(36.0);
                    });
            });
    }

    fn start_content(&mut self, ui: &mut Ui, engine: &mut Engine, width: f32) {
        self.start_header(ui, engine);
        let Some(role) = self.settings.role else {
            self.start_roles(ui, width);
            return;
        };
        self.start_actions(ui, engine, width);
        self.start_venues(ui, engine, width);
        // Recent shows and the examples, side by side.
        let half = (width - 24.0) / 2.0;
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 24.0;
            ui.vertical(|ui| {
                ui.set_width(half);
                self.start_recent(ui, engine);
            });
            ui.vertical(|ui| {
                ui.set_width(half);
                self.start_examples(ui, engine, half);
            });
        });
        self.start_footer(ui, role);
    }

    /// The logo, what Studio is for, and the way back to the open show.
    fn start_header(&mut self, ui: &mut Ui, engine: &Engine) {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.add(
                    egui::Image::new(icons::named("logo-word"))
                        .fit_to_exact_size(egui::vec2(260.0, 51.0)),
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new(tr("Build your scene."))
                        .font(theme::head(22.0))
                        .color(INK),
                );
                ui.label(theme::dim(tr(
                    "Prepare the stage, the fixtures and the scenes here; the console plays them.",
                )));
            });
            if self.settings.role.is_some() {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                    let back = trf("Back to {} ›", &[&engine.show.name]);
                    if theme::btn(ui, back, false, BRAND).clicked() {
                        self.dialog = None;
                    }
                });
            }
        });
    }

    /// What to do now: a new show, or open one.
    fn start_actions(&mut self, ui: &mut Ui, engine: &mut Engine, width: f32) {
        section(ui, tr("Start"));
        let size = Vec2::new(columns(width, 2, CARD_GAP), 150.0);
        let mut new_show = false;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = CARD_GAP;
            let new_show_card = Card {
                mark: Mark::Picture(icons::named("welcome-scratch")),
                title: tr("New show"),
                line: tr("An empty floor: add trusses and fixtures"),
            };
            new_show = new_show_card.show(ui, size).clicked();
            let open_card = Card {
                mark: Mark::Picture(icons::named("welcome-open")),
                title: tr("Open a show"),
                line: tr("From this computer or a USB stick"),
            };
            if open_card.show(ui, size).clicked() {
                self.open_dialog(Dialog::Files);
            }
        });
        if new_show {
            self.open(engine, Show::new(&self.free_name(tr("New show"))), true);
            engine.say(tr(
                "Empty floor: add a truss and fixtures with + on the stage, or the tools on the right",
            ));
        }
    }

    /// Saved venues (D196): one click starts a new show there.
    fn start_venues(&mut self, ui: &mut Ui, engine: &mut Engine, width: f32) {
        let venues = self.venues();
        if venues.is_empty() {
            return;
        }
        section(ui, tr("New show in a venue"));
        let size = Vec2::new(columns(width, 4, CARD_GAP), 118.0);
        for row in venues.chunks(4) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = CARD_GAP;
                for venue in row {
                    let venue_card = Card {
                        mark: Mark::Icon(Icon::WalkInLights, CUE),
                        title: venue,
                        line: tr("The rig is ready, the line-up is empty"),
                    };
                    if venue_card.show(ui, size).clicked() {
                        self.new_show_at(engine, venue);
                    }
                }
            });
            ui.add_space(CARD_GAP);
        }
    }

    /// The example shows, one low card each; a click opens it.
    fn start_examples(&mut self, ui: &mut Ui, engine: &mut Engine, width: f32) {
        section(ui, tr("Example shows"));
        for show in Show::examples() {
            let example_card = Card {
                mark: Mark::Picture(icons::named("welcome-example")),
                title: &show.name,
                line: &what_is_in(show),
            };
            if example_card.show(ui, Vec2::new(width, 76.0)).clicked() {
                let opened = trf(
                    "Example show: {}. Step 1 Scenery shows the rig, 2 Build the scenes; the console plays them",
                    &[&show.name],
                );
                self.open(engine, show.clone(), true);
                engine.say(&opened);
            }
            ui.add_space(10.0);
        }
    }

    /// Who you are, and the version.
    fn start_footer(&mut self, ui: &mut Ui, role: Role) {
        ui.add_space(28.0);
        ui.separator();
        ui.horizontal(|ui| {
            let name = super::role::ROLES
                .iter()
                .find(|(one, _, _)| *one == role)
                .map_or("", |(_, name, _)| tr(name));
            ui.label(theme::dim(trf("You work as: {}", &[&name])));
            if ui.link(tr("Change")).clicked() {
                self.open_dialog(Dialog::Role);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(theme::dim(crate::shell::run::version()));
            });
        });
    }

    /// The shows on this computer and a USB stick, newest first.
    fn start_recent(&mut self, ui: &mut Ui, engine: &mut Engine) {
        section(ui, tr("Recent shows"));
        let recent: Vec<(Place, String)> = [Place::Internal, Place::Usb]
            .into_iter()
            .flat_map(|place| self.store.shows(place).into_iter().map(move |n| (place, n)))
            .take(8)
            .collect();
        if recent.is_empty() {
            ui.label(theme::dim(tr(
                "No shows yet: start one above, or open an example",
            )));
            return;
        }
        Frame::new()
            .fill(PANEL)
            .stroke(Stroke::new(1.0, LINE))
            .corner_radius(CornerRadius::same(12))
            .inner_margin(Margin::same(6))
            .show(ui, |ui| {
                for (place, name) in recent {
                    if self.recent_row(ui, place, &name) {
                        self.open_file(engine, place, &name);
                    }
                }
            });
    }

    /// One recent show: its name, and where it is kept on the right. True when clicked.
    fn recent_row(&self, ui: &mut Ui, place: Place, name: &str) -> bool {
        let size = Vec2::new(ui.available_width(), 44.0);
        let (rect, response) = ui.allocate_exact_size(size, Sense::click());
        if response.hovered() {
            ui.painter()
                .rect_filled(rect, CornerRadius::same(8), PANEL2);
        }
        let painter = ui.painter_at(rect);
        let middle = rect.center().y;
        let icon_centre = egui::pos2(rect.min.x + 22.0, middle);
        icons::paint(ui, icon_centre, 8.0, Icon::Folder, BRAND);
        painter.text(
            egui::pos2(rect.min.x + 44.0, middle),
            egui::Align2::LEFT_CENTER,
            name,
            theme::head(15.0),
            INK,
        );
        painter.text(
            egui::pos2(rect.max.x - 14.0, middle),
            egui::Align2::RIGHT_CENTER,
            self.store.place_name(place),
            egui::FontId::proportional(13.0),
            DIM,
        );
        response
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked()
    }

    /// First start: who are you, as four big cards.
    fn start_roles(&mut self, ui: &mut Ui, width: f32) {
        ui.add_space(26.0);
        ui.label(
            RichText::new(tr("Who are you?"))
                .font(theme::head(22.0))
                .color(INK),
        );
        ui.label(theme::dim(tr(
            "Studio shows the steps that fit your work. You can change this in View › Role.",
        )));
        ui.add_space(12.0);
        let size = Vec2::new(columns(width, 2, CARD_GAP), 120.0);
        let marks = [
            (Icon::Song, CUE),
            (Icon::Artist, BRAND),
            (Icon::WalkInLights, theme::AMBER),
            (Icon::Scene, theme::FX),
        ];
        for (row, row_marks) in super::role::ROLES.chunks(2).zip(marks.chunks(2)) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = CARD_GAP;
                for ((role, name, about), (icon, colour)) in row.iter().zip(row_marks) {
                    let role_card = Card {
                        mark: Mark::Icon(*icon, *colour),
                        title: tr(name),
                        line: tr(about),
                    };
                    if role_card.show(ui, size).clicked() {
                        self.set_role(*role);
                    }
                }
            });
            ui.add_space(CARD_GAP);
        }
    }
}
