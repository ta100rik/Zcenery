//! Icons on screen: a picture or tinted icon in a rectangle, icon buttons, an icon with a
//! label, a coloured dot and a picture tile.

use super::icon::Icon;
use super::shapes::paint;
use crate::theme::{BG, INK, PROG, head};
use eframe::egui::{self, Color32, ImageSource, Rect, Response, RichText, Sense, Ui, Vec2};

/// A picture (scenery piece, fixture, start-screen tile) in its own colours.
pub fn picture(ui: &Ui, rect: Rect, src: ImageSource<'static>) {
    draw(ui, rect, src, Color32::WHITE);
}

/// Paints an SVG into `rect`, tinted. Every SVG is loaded once, at one size, and scaled:
/// loading one picture at several sizes (fader strip and big button) left it blank
/// in the other window.
pub fn draw(ui: &Ui, rect: Rect, src: ImageSource<'static>, tint: Color32) {
    let hint = egui::SizeHint::Size {
        width: 96,
        height: 96,
        maintain_aspect_ratio: true,
    };
    if let Ok(egui::load::TexturePoll::Ready { texture }) =
        src.load(ui.ctx(), egui::TextureOptions::LINEAR, hint)
    {
        let uv = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
        ui.painter().image(texture.id, rect, uv, tint);
    } else {
        ui.ctx().request_repaint();
    }
}

/// A square button with an icon; `on` lights it in `accent`.
pub fn button(ui: &mut Ui, icon: Icon, tip: &str, on: bool, accent: Color32) -> Response {
    let button = egui::Button::new("").min_size(Vec2::new(48.0, 44.0));
    let button = if on { button.fill(accent) } else { button };
    let response = ui.add(button).on_hover_text(tip);
    paint(
        ui,
        response.rect.center(),
        10.0,
        icon,
        if on { BG } else { accent },
    );
    response
}

/// A button with an icon before its text, as high as the other buttons; `on` fills it with
/// `accent`, else only the icon has that colour.
pub fn tab(ui: &mut Ui, icon: Icon, text: &str, on: bool, accent: Color32) -> Response {
    let (icon_colour, ink) = if on { (BG, BG) } else { (accent, INK) };
    let (response, icon_at) = text_with_mark(ui, text, on, accent, ink);
    paint(ui, icon_at, 8.0, icon, icon_colour);
    response
}

/// How wide a [`tab`] with `text` is when nothing has to be cut short.
pub fn tab_width(ui: &Ui, text: &str) -> f32 {
    let label = ui.painter().layout_job(one_line(text, INK, f32::INFINITY));
    AROUND_TEXT + label.size().x
}

/// A [`tab`] with a picture in its own colours instead of an icon.
pub fn picture_tab(
    ui: &mut Ui,
    src: ImageSource<'static>,
    text: &str,
    on: bool,
    accent: Color32,
) -> Response {
    let ink = if on { BG } else { INK };
    let (response, picture_at) = text_with_mark(ui, text, on, accent, ink);
    let size = Vec2::new(26.0, 22.0);
    picture(ui, Rect::from_center_size(picture_at, size), src);
    response
}

/// The parts of a [`tab`] beside its text: the edges, the mark and the gap after it.
const MARGIN: f32 = 12.0;
const MARK: f32 = 20.0;
const GAP: f32 = 8.0;
const AROUND_TEXT: f32 = MARGIN + MARK + GAP + MARGIN;

/// A button with room for an icon or a small picture on its left; gives the middle of it.
/// A text wider than the panel ends in "…".
fn text_with_mark(
    ui: &mut Ui,
    text: &str,
    on: bool,
    accent: Color32,
    ink: Color32,
) -> (Response, egui::Pos2) {
    let room = ui.max_rect().width() - AROUND_TEXT;
    let label = ui.painter().layout_job(one_line(text, ink, room));
    let width = AROUND_TEXT + label.size().x;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 44.0), Sense::click());
    response
        .widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), on, text));
    let look = ui.style().interact(&response);
    let fill = if on { accent } else { look.weak_bg_fill };
    let edge = egui::StrokeKind::Inside;
    ui.painter()
        .rect(rect, look.corner_radius, fill, look.bg_stroke, edge);
    let text_at = egui::pos2(
        rect.left() + MARGIN + MARK + GAP,
        rect.center().y - label.size().y / 2.0,
    );
    ui.painter().galley(text_at, label, ink);
    let mark_at = egui::pos2(rect.left() + MARGIN + MARK / 2.0, rect.center().y);
    (response, mark_at)
}

/// A button's text on one line, cut short where it is wider than `room`.
fn one_line(text: &str, ink: Color32, room: f32) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), head(15.0), ink);
    job.wrap = egui::text::TextWrapping::truncate_at_width(room);
    job
}

/// The delete button, the same everywhere (Zyad, 24 Dec: "delete function should be a
/// icon of a bin"): a red bin, `tip` (such as "Delete") on hover, and how many it deletes
/// beside the bin when that is more than one.
pub fn delete_button(ui: &mut Ui, tip: &str, count: usize) -> Response {
    let text = if count > 1 {
        RichText::new(format!("      {count}")).color(PROG)
    } else {
        RichText::new("")
    };
    let response = ui
        .add(egui::Button::new(text).min_size(Vec2::new(40.0, 32.0)))
        .on_hover_text(tip);
    let at = if count > 1 {
        response.rect.left_center() + Vec2::new(16.0, 0.0)
    } else {
        response.rect.center()
    };
    paint(ui, at, 8.0, Icon::Delete, PROG);
    response
}

/// The bin at the end of a list row: the same red bin, small enough for the row.
pub fn row_delete_button(ui: &mut Ui, tip: &str) -> Response {
    // The touch-sized buttons of the theme would make every row twice as tall.
    let response = ui
        .scope(|ui| {
            ui.spacing_mut().interact_size.y = 22.0;
            ui.spacing_mut().button_padding = Vec2::new(4.0, 2.0);
            ui.add(egui::Button::new("").min_size(Vec2::new(26.0, 22.0)))
        })
        .inner
        .on_hover_text(tip);
    paint(ui, response.rect.center(), 6.5, Icon::Delete, PROG);
    response
}

/// A line in a right-click menu that deletes: the bin, then `text`.
pub fn delete_item(ui: &mut Ui, text: &str) -> Response {
    let response = ui.add(egui::Button::new(format!("      {text}")));
    paint(
        ui,
        response.rect.left_center() + Vec2::new(12.0, 0.0),
        6.0,
        Icon::Delete,
        PROG,
    );
    response
}

/// A button with an icon before its text (the text makes room with leading spaces).
pub fn labelled(ui: &mut Ui, icon: Icon, text: RichText, col: Color32) -> Response {
    let response = ui.add(egui::Button::new(text).min_size(Vec2::new(48.0, 40.0)));
    paint(
        ui,
        response.rect.left_center() + Vec2::new(16.0, 0.0),
        8.0,
        icon,
        col,
    );
    response
}

/// An icon on its own, the size of a line of text.
pub fn show(ui: &mut Ui, icon: Icon, col: Color32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover());
    paint(ui, rect.center(), 8.0, icon, col);
    resp
}

/// A coloured status dot.
pub fn dot(ui: &mut Ui, col: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(10.0, 18.0), Sense::hover());
    ui.painter().circle_filled(rect.center(), 4.0, col);
}

/// A start-screen tile as in the prototype: the picture at the top left, a bold title below.
pub fn tile(ui: &mut Ui, src: ImageSource<'static>, text: &str) -> Response {
    let response = ui.add(egui::Button::new("").min_size(Vec2::new(222.0, 150.0)));
    let rect: Rect = response.rect;
    picture(
        ui,
        Rect::from_min_size(rect.min + Vec2::new(16.0, 16.0), Vec2::splat(44.0)),
        src,
    );
    ui.painter().text(
        rect.min + Vec2::new(16.0, 78.0),
        egui::Align2::LEFT_TOP,
        text,
        head(19.0),
        INK,
    );
    response
}
