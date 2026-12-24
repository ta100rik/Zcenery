//! The keys: where each one stands, pressing, holding for more and repeating, and painting.

use super::*;

/// The key under the finger.
#[derive(Clone, Copy, Debug)]
pub(super) struct HeldKey {
    pub(super) id: Id,
    pub(super) key: KeyCap,
    pub(super) rect: Rect,
    pub(super) since: f64,
    pub(super) repeated_at: f64,
    /// Where the finger came down, to measure a slide along the space bar from.
    pub(super) landed_x: f32,
    /// The cursor steps the slide made so far (negative: to the left).
    pub(super) cursor_steps: i32,
    pub(super) slid: bool,
    /// Which of the key's extras the finger is on, once they show.
    pub(super) chosen: usize,
}
impl HeldKey {
    pub(super) fn shows_more(&self, now: f64) -> bool {
        !self.key.more.is_empty() && now - self.since >= HOLD_FOR_MORE
    }

    /// The row of extras above the key, inside the screen.
    pub(super) fn more_rect(&self, screen: Rect) -> Rect {
        let width = self.rect.width() * self.key.more.len() as f32;
        let left = self
            .rect
            .left()
            .min(screen.right() - width)
            .max(screen.left());
        Rect::from_min_size(
            pos2(left, self.rect.top() - self.rect.height() - GAP),
            vec2(width, self.rect.height()),
        )
    }
}

/// A key and where it stands.
pub(super) struct PlacedKey {
    pub(super) row: usize,
    pub(super) column: usize,
    pub(super) key: KeyCap,
    pub(super) rect: Rect,
}

impl OnScreenKeyboard {
    /// The rows of keys of the page.
    pub(super) fn keys(&mut self, ui: &mut Ui, area: Rect, events: &mut Vec<Event>) {
        for placed in self.place_keys(area) {
            let id = ui
                .scope_id()
                .with((self.page as u8, placed.row, placed.column));
            self.key(ui, id, placed.key, placed.rect, events);
        }
        self.draw_held(ui);
    }

    /// Where each key of the page stands: rows of equal keys, centred, the last row at the
    /// bottom.
    pub(super) fn place_keys(&self, area: Rect) -> Vec<PlacedKey> {
        let rows = self.page.rows();
        let key_height = self.preferences.size.height();
        let units = rows
            .iter()
            .map(|row| row.iter().map(|key| key.width).sum::<f32>())
            .fold(0.0_f32, f32::max);
        let unit = (area.width() + GAP) / units;
        let first_row = 4 - rows.len();
        let mut placed = vec![];
        for (row, keys) in rows.into_iter().enumerate() {
            let top = area.top() + (first_row + row) as f32 * (key_height + GAP);
            let row_width: f32 = keys.iter().map(|key| key.width * unit).sum::<f32>() - GAP;
            let mut left = area.center().x - row_width / 2.0;
            for (column, key) in keys.into_iter().enumerate() {
                let size = vec2(key.width * unit - GAP, key_height);
                placed.push(PlacedKey {
                    row,
                    column,
                    key,
                    rect: Rect::from_min_size(pos2(left, top), size),
                });
                left += key.width * unit;
            }
        }
        placed
    }

    pub(super) fn key(
        &mut self,
        ui: &mut Ui,
        id: Id,
        key: KeyCap,
        rect: Rect,
        events: &mut Vec<Event>,
    ) {
        let response = ui.interact(rect, id, Sense::drag());
        let now = ui.input(|input| input.time);
        if response.drag_started() {
            self.held = Some(HeldKey {
                id,
                key,
                rect,
                since: now,
                repeated_at: now,
                landed_x: response
                    .interact_pointer_pos()
                    .map_or(rect.center().x, |pointer| pointer.x),
                cursor_steps: 0,
                slid: false,
                chosen: 0,
            });
            self.press(key.action, now, events);
        }
        if let Some(mut held) = self.held.filter(|held| held.id == id) {
            if response.dragged() {
                self.hold(&mut held, &response, now, events);
                self.held = Some(held);
            }
            if response.drag_stopped() {
                self.held = None;
                self.release(&held, now, events);
            }
        }
        self.paint_key(ui, key, rect, response.is_pointer_button_down_on());
    }

    /// Shift and backspace act at once; the rest when the finger lifts.
    pub(super) fn press(&mut self, action: KeyAction, now: f64, events: &mut Vec<Event>) {
        match action {
            KeyAction::Shift => self.typist.tap_shift(now),
            KeyAction::Backspace => events.extend(self.typist.backspace()),
            _ => {}
        }
    }

    pub(super) fn hold(
        &mut self,
        held: &mut HeldKey,
        response: &Response,
        now: f64,
        events: &mut Vec<Event>,
    ) {
        match held.key.action {
            KeyAction::Backspace => {
                if now - held.since > REPEAT_AFTER && now - held.repeated_at > REPEAT_EVERY {
                    held.repeated_at = now;
                    events.extend(self.typist.backspace());
                }
            }
            KeyAction::Space => {
                let Some(pointer) = response.interact_pointer_pos() else {
                    return;
                };
                let travel = pointer.x - held.landed_x;
                let past_dead_zone = travel.abs() - SWIPE_DEAD_ZONE;
                let steps = if past_dead_zone > 0.0 {
                    (1 + (past_dead_zone / SWIPE_STEP) as i32) * travel.signum() as i32
                } else {
                    0
                };
                while held.cursor_steps != steps {
                    let (key, step) = if steps < held.cursor_steps {
                        (Key::ArrowLeft, -1)
                    } else {
                        (Key::ArrowRight, 1)
                    };
                    held.cursor_steps += step;
                    held.slid = true;
                    events.extend(self.typist.move_cursor(key));
                }
            }
            _ if held.shows_more(now) => {
                let screen = response.ctx.content_rect();
                let more = held.more_rect(screen);
                if let Some(pointer) = response.interact_pointer_pos() {
                    let cell = ((pointer.x - more.left()) / held.rect.width()).floor();
                    held.chosen = (cell.max(0.0) as usize).min(held.key.more.len() - 1);
                }
            }
            _ => {}
        }
    }

    pub(super) fn release(&mut self, held: &HeldKey, now: f64, events: &mut Vec<Event>) {
        match held.key.action {
            KeyAction::Character(text) => {
                let text = if held.shows_more(now) {
                    held.key.more[held.chosen]
                } else {
                    text
                };
                events.extend(self.typist.type_text(text));
            }
            KeyAction::Space if !held.slid => {
                events.extend(self.typist.type_space(now));
            }
            KeyAction::Enter => events.extend(self.typist.enter()),
            KeyAction::Page(page) => self.page = page,
            KeyAction::Space | KeyAction::Shift | KeyAction::Backspace => {}
        }
    }

    pub(super) fn paint_key(&self, ui: &Ui, key: KeyCap, rect: Rect, down: bool) {
        let special = !matches!(key.action, KeyAction::Character(_) | KeyAction::Space);
        let fill = match (down, special) {
            (true, _) => theme::LINE,
            (false, true) => theme::KEY,
            (false, false) => theme::KEYHI,
        };
        let painter = ui.painter();
        painter.rect_filled(rect, 7.0, fill);
        let centre = rect.center();
        let icon_size = 11.0;
        match key.action {
            KeyAction::Character(text) => {
                let text = if self.typist.capitals() && self.page == Page::Letters {
                    text.to_uppercase()
                } else {
                    text.to_owned()
                };
                let size = match self.page {
                    Page::Numbers => 26.0,
                    _ => 21.0,
                };
                painter.text(
                    centre,
                    Align2::CENTER_CENTER,
                    text,
                    FontId::proportional(size),
                    theme::INK,
                );
                // The digit of a top-row key, small in its corner.
                if let Some(first) = key.more.first()
                    && first.chars().all(|letter| letter.is_ascii_digit())
                    && self.page == Page::Letters
                {
                    painter.text(
                        rect.right_top() + vec2(-6.0, 4.0),
                        Align2::RIGHT_TOP,
                        *first,
                        FontId::proportional(11.0),
                        theme::DIM,
                    );
                }
            }
            KeyAction::Shift => {
                let (icon, colour) = match self.typist.shift() {
                    Shift::Off if self.typist.capitals() => (Icon::ShiftOnce, theme::INK),
                    Shift::Off => (Icon::Shift, theme::INK),
                    Shift::Once => (Icon::ShiftOnce, theme::BRAND),
                    Shift::Locked => (Icon::CapsLock, theme::BRAND),
                };
                icons::paint(ui, centre, icon_size, icon, colour);
            }
            KeyAction::Backspace => {
                icons::paint(ui, centre, icon_size, Icon::Backspace, theme::INK)
            }
            KeyAction::Enter => {
                painter.rect_filled(rect, 7.0, theme::BRAND);
                icons::paint(ui, centre, icon_size, Icon::Enter, theme::BG);
            }
            KeyAction::Space => {}
            KeyAction::Page(page) => {
                let label = match page {
                    Page::Letters => "ABC",
                    Page::Symbols => "?123",
                    Page::MoreSymbols => "=\\<",
                    Page::Numbers => "",
                };
                painter.text(
                    centre,
                    Align2::CENTER_CENTER,
                    label,
                    theme::head(15.0),
                    theme::INK,
                );
            }
        }
    }

    /// The held letter, big above the finger, or the key's extras to slide to.
    pub(super) fn draw_held(&self, ui: &Ui) {
        let Some(held) = self.held else {
            return;
        };
        let KeyAction::Character(text) = held.key.action else {
            return;
        };
        let now = ui.input(|input| input.time);
        let painter = ui
            .ctx()
            .layer_painter(LayerId::new(Order::Debug, Id::unique("keyboard bubble")));
        if held.shows_more(now) {
            let more = held.more_rect(ui.ctx().content_rect());
            painter.rect_filled(more.expand(3.0), 8.0, theme::PANEL);
            painter.rect_stroke(
                more.expand(3.0),
                8.0,
                Stroke::new(1.0, theme::LINE),
                egui::StrokeKind::Inside,
            );
            for (index, extra) in held.key.more.iter().enumerate() {
                let cell = Rect::from_min_size(
                    more.min + vec2(held.rect.width() * index as f32, 0.0),
                    held.rect.size(),
                );
                if index == held.chosen {
                    painter.rect_filled(cell.shrink(2.0), 6.0, theme::BRAND);
                }
                let colour = if index == held.chosen {
                    theme::BG
                } else {
                    theme::INK
                };
                painter.text(
                    cell.center(),
                    Align2::CENTER_CENTER,
                    *extra,
                    FontId::proportional(22.0),
                    colour,
                );
            }
            return;
        }
        let text = if self.typist.capitals() && self.page == Page::Letters {
            text.to_uppercase()
        } else {
            text.to_owned()
        };
        let bubble = Rect::from_center_size(
            held.rect.center_top() - vec2(0.0, held.rect.height() * 0.6),
            held.rect.size() * vec2(1.2, 1.1),
        );
        painter.rect_filled(bubble, 8.0, theme::KEYHI);
        painter.text(
            bubble.center(),
            Align2::CENTER_CENTER,
            text,
            FontId::proportional(30.0),
            theme::INK,
        );
    }
}
