//! Colours and small shared widgets, from the brand and the prototype.

use eframe::egui::{
    self, Color32, CornerRadius, FontId, Frame, Margin, Response, RichText, Stroke, Ui, Vec2,
};
use lc_model::FixtureLook;

pub const BG: Color32 = Color32::from_rgb(0x0A, 0x0D, 0x14);
pub const PANEL: Color32 = Color32::from_rgb(0x12, 0x18, 0x26);
pub const PANEL2: Color32 = Color32::from_rgb(0x1A, 0x22, 0x33);
pub const LINE: Color32 = Color32::from_rgb(0x2A, 0x34, 0x48);
pub const INK: Color32 = Color32::from_rgb(0xE8, 0xEC, 0xF4);
pub const DIM: Color32 = Color32::from_rgb(0x8A, 0x94, 0xA8);
pub const BRAND: Color32 = Color32::from_rgb(0x38, 0xD4, 0xF2);
pub const SEL: Color32 = Color32::from_rgb(0xFF, 0x3D, 0x81);
pub const PROG: Color32 = Color32::from_rgb(0xFF, 0x62, 0x62);
pub const CUE: Color32 = Color32::from_rgb(0x45, 0xD9, 0x8C);
pub const FX: Color32 = Color32::from_rgb(0xC3, 0x8C, 0xFF);
pub const SKY: Color32 = Color32::from_rgb(0x9B, 0xD7, 0xFF);
pub const GRP: Color32 = Color32::from_rgb(0x5A, 0xAA, 0xFF);
pub const KEY: Color32 = Color32::from_rgb(0x16, 0x1E, 0x2D);
pub const KEYHI: Color32 = Color32::from_rgb(0x22, 0x2C, 0x40);
pub const AMBER: Color32 = Color32::from_rgb(0xFF, 0xB2, 0x24);

/// Dark style with big touch targets.
/// The prototype's heading and button font (Space Grotesk); body text is Inter,
/// numbers and file names `JetBrains` Mono. All three are SIL Open Font License fonts.
const HEAD: &str = "head";

/// A font for headings, buttons and keys.
#[must_use]
pub fn head(size: f32) -> FontId {
    FontId::new(size, egui::FontFamily::Name(HEAD.into()))
}

/// Loads the prototype's fonts. Once, at start (loading fonts every frame is slow).
pub fn fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    for (name, bytes) in [
        (
            "inter",
            &include_bytes!("../assets/fonts/Inter-Regular.ttf")[..],
        ),
        (
            "space",
            &include_bytes!("../assets/fonts/SpaceGrotesk-SemiBold.ttf")[..],
        ),
        (
            "jetbrains",
            &include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf")[..],
        ),
    ] {
        fonts
            .font_data
            .insert(name.into(), egui::FontData::from_static(bytes).into());
    }
    let fam = |fonts: &mut egui::FontDefinitions, family: egui::FontFamily, first: &str| {
        let list = fonts.families.entry(family).or_default();
        list.insert(0, first.into());
    };
    fam(&mut fonts, egui::FontFamily::Proportional, "inter");
    fam(&mut fonts, egui::FontFamily::Monospace, "jetbrains");
    let body = fonts.families[&egui::FontFamily::Proportional].clone();
    fonts.families.insert(
        egui::FontFamily::Name(HEAD.into()),
        [vec!["space".into()], body].concat(),
    );
    ctx.set_fonts(fonts);
}

pub fn setup(ctx: &egui::Context) {
    let mut style = (*ctx.global_style()).clone();
    let visuals = &mut style.visuals;
    *visuals = egui::Visuals::dark();
    visuals.panel_fill = PANEL;
    visuals.window_fill = PANEL;
    visuals.extreme_bg_color = Color32::BLACK;
    visuals.override_text_color = Some(INK);
    visuals.selection.bg_fill = BRAND;
    visuals.selection.stroke = Stroke::new(1.0, BG);
    for w in [
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
        &mut visuals.widgets.open,
    ] {
        w.corner_radius = CornerRadius::same(7);
    }
    visuals.widgets.inactive.weak_bg_fill = KEY;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, LINE);
    visuals.widgets.hovered.weak_bg_fill = KEYHI;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, BRAND);
    visuals.widgets.active.weak_bg_fill = KEYHI;
    // Made for fingers (D122): about 44 px to tap, room between, big ticks and scroll bars.
    style.spacing.item_spacing = Vec2::new(8.0, 8.0);
    style.spacing.button_padding = Vec2::new(14.0, 8.0);
    style.spacing.interact_size.y = 44.0;
    style.spacing.icon_width = 22.0;
    style.spacing.icon_width_inner = 14.0;
    style.spacing.slider_rail_height = 10.0;
    style.spacing.scroll.bar_width = 14.0;
    style
        .text_styles
        .insert(egui::TextStyle::Body, FontId::proportional(15.0));
    style
        .text_styles
        .insert(egui::TextStyle::Button, head(15.0));
    style
        .text_styles
        .insert(egui::TextStyle::Small, FontId::proportional(13.0));
    style
        .text_styles
        .insert(egui::TextStyle::Heading, head(22.0));
    // Always dark, whatever the computer's own setting: on Windows or a Mac in light mode egui
    // would otherwise switch to its light style, with dark text on Zcenery's dark panels.
    let style = std::sync::Arc::new(style);
    ctx.set_style_of(egui::Theme::Dark, std::sync::Arc::clone(&style));
    ctx.set_style_of(egui::Theme::Light, style);
    ctx.set_theme(egui::Theme::Dark);
}

/// The light colour of an output, with its intensity as brightness.
#[must_use]
pub fn light(look: &FixtureLook, min: f32) -> Color32 {
    let [red, green, blue] = look.rgb();
    let scale = ((look.dim / 100.0) as f32).max(min);
    let channel = |x: f64| ((x as f32) * 255.0 * scale).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgb(channel(red), channel(green), channel(blue))
}

/// Text that reads well on a filled shape: dark on light colours, light on dark ones.
#[must_use]
pub fn ink_on(fill: Color32) -> Color32 {
    if fill.intensity() > 0.35 { BG } else { INK }
}

/// A one-line text field with its text in the middle of its height, like the buttons beside it.
pub fn text_field(text: &mut String) -> egui::TextEdit<'_> {
    egui::TextEdit::singleline(text).align(egui::Align2::LEFT_CENTER)
}

/// A key-like button; `on` draws it lit in `accent`.
pub fn btn(ui: &mut Ui, text: impl Into<String>, on: bool, accent: Color32) -> Response {
    let label = RichText::new(text.into()).family(head(0.0).family);
    let button = if on {
        egui::Button::new(label.color(BG).strong())
            .fill(accent)
            .stroke(Stroke::new(1.0, accent))
    } else {
        egui::Button::new(label)
    };
    ui.add(button.min_size(Vec2::new(48.0, 44.0)))
}

/// A small outlined chip (groups).
pub fn chip(ui: &mut Ui, text: impl Into<String>, on: bool, accent: Color32) -> Response {
    let label = RichText::new(text.into()).family(head(0.0).family);
    let button = if on {
        egui::Button::new(label.color(BG).strong()).fill(accent)
    } else {
        egui::Button::new(label.color(accent))
            .fill(KEY)
            .stroke(Stroke::new(1.0, accent.gamma_multiply(0.45)))
    };
    ui.add(button.min_size(Vec2::new(44.0, 40.0)))
}

/// A rounded card.
pub fn card<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    Frame::new()
        .fill(PANEL2)
        .stroke(Stroke::new(1.0, LINE))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::symmetric(12, 10))
        .show(ui, |ui| ui.vertical(add).inner)
        .inner
}

/// A row "label  −  value  +"; returns -1, 0 or +1.
/// In a column the keys line up on the right. In a row (several steppers side
/// by side) they follow the label, so steppers never draw over each other.
pub fn stepper(ui: &mut Ui, label: &str, value: &str) -> i32 {
    let mut step = 0;
    let layout = if ui.layout().is_horizontal() {
        egui::Layout::left_to_right(egui::Align::Center)
    } else {
        egui::Layout::right_to_left(egui::Align::Center)
    };
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).color(DIM));
        ui.with_layout(layout, |ui| {
            // Right to left adds + first; left to right adds − first.
            let rtl = ui.layout().prefer_right_to_left();
            let keys: [(&str, i32); 2] = if rtl {
                [("+", 1), ("−", -1)]
            } else {
                [("−", -1), ("+", 1)]
            };
            if btn(ui, keys[0].0, false, BRAND).clicked() {
                step = keys[0].1;
            }
            ui.add_sized(
                [86.0, 30.0],
                egui::Label::new(RichText::new(value).strong()),
            );
            if btn(ui, keys[1].0, false, BRAND).clicked() {
                step = keys[1].1;
            }
        });
    });
    step
}

/// Width of a [`mini`] look.
#[must_use]
pub fn mini_width(look: &[FixtureLook], size: f32) -> f32 {
    let n = look.len().max(1) as f32;
    ((size + 3.0) * n).max(size)
}

/// Paints a [`mini`] look starting at `left` (its vertical middle).
pub fn mini_at(painter: &egui::Painter, left: egui::Pos2, look: &[FixtureLook], size: f32) {
    for (i, look_now) in look.iter().enumerate() {
        let centre = left + Vec2::new((size + 3.0) * i as f32 + size / 2.0, 0.0);
        painter.circle(
            centre,
            size / 2.0,
            light(look_now, 0.08),
            Stroke::new(1.0, Color32::from_black_alpha(120)),
        );
    }
}

/// Dimmed small text.
#[must_use]
pub fn dim(text: impl Into<String>) -> RichText {
    RichText::new(text).color(DIM)
}

/// Monospace text (DMX, file names).
#[must_use]
pub fn mono(text: impl Into<String>, size: f32) -> RichText {
    RichText::new(text).font(FontId::monospace(size))
}

/// The brand's LED strip (amber, magenta, cyan) as in the prototype, or one colour.
pub fn led(ui: &Ui, rect: egui::Rect, solid: Option<Color32>) {
    let stops: &[(f32, Color32)] = match solid {
        Some(colour) => &[(0.0, colour), (1.0, colour)],
        None => &[(0.0, AMBER), (0.55, SEL), (1.0, BRAND)],
    };
    let mut mesh = egui::Mesh::default();
    for (index, (at, colour)) in stops.iter().enumerate() {
        let x = rect.left() + rect.width() * at;
        mesh.colored_vertex(egui::pos2(x, rect.top()), *colour);
        mesh.colored_vertex(egui::pos2(x, rect.bottom()), *colour);
        if index > 0 {
            let i = (index * 2) as u32;
            mesh.add_triangle(i - 2, i - 1, i);
            mesh.add_triangle(i - 1, i, i + 1);
        }
    }
    ui.painter().add(mesh);
}

/// The prototype's mode switch: one outlined bar, the chosen part filled in its colour.
pub fn segmented<T: PartialEq + Copy>(
    ui: &mut Ui,
    items: &[(T, &str, Color32)],
    cur: T,
) -> Option<T> {
    let mut picked = None;
    egui::Frame::new()
        .stroke(Stroke::new(1.0, LINE))
        .corner_radius(8)
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.horizontal(|ui| {
                for (value, name, colour) in items {
                    let on = *value == cur;
                    let label =
                        RichText::new(*name)
                            .font(head(15.0))
                            .color(if on { BG } else { DIM });
                    let button = egui::Button::new(label)
                        .fill(if on { *colour } else { Color32::TRANSPARENT })
                        .stroke(Stroke::NONE)
                        .corner_radius(0)
                        .min_size(Vec2::new(42.0, 36.0));
                    if ui.add(button).clicked() {
                        picked = Some(*value);
                    }
                }
            });
        });
    picked
}

/// True for half a second each time `now` changes for this `key` (D123): a screen follows
/// what plays (a scroll area needs a few frames to know its size), then lets the user
/// scroll freely.
pub fn changed<T: Clone + PartialEq + Send + Sync + 'static>(ui: &Ui, key: &str, now: T) -> bool {
    let id = egui::Id::unique(("changed", key));
    let time = ui.input(|i| i.time);
    ui.ctx().data_mut(|data| {
        let since = match data.get_temp::<(T, f64)>(id) {
            Some((value, at)) if value == now => at,
            _ => {
                data.insert_temp(id, (now, time));
                time
            }
        };
        time - since < 0.5
    })
}

/// Whether to scroll to what plays (D123): yes from the moment `now` changes for this `key`
/// or the view size changes, until it is `visible` once; then the user scrolls freely.
pub fn follow<T: Clone + PartialEq + Send + Sync + 'static>(
    ui: &Ui,
    key: &str,
    now: T,
    visible: bool,
) -> bool {
    let id = egui::Id::unique(("follow", key));
    // A new size (window opened, panel resized) re-centres the item too.
    let size = ui.clip_rect().size().round();
    ui.ctx().data_mut(|data| {
        let done = match data.get_temp::<(T, Vec2, bool)>(id) {
            Some((value, known_size, done)) if value == now && known_size == size => done,
            _ => false,
        };
        data.insert_temp(id, (now, size, done || visible));
        !done && !visible
    })
}
