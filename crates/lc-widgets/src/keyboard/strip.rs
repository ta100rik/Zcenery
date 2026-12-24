//! The strip above the keys: one hand, key size and hide.

use super::*;

fn tool_button(ui: &mut Ui, cell: Rect, icon: Icon, tip: &str) -> Response {
    let response = ui
        .interact(
            cell,
            ui.scope_id().with(("tool", cell.left() as i32)),
            Sense::click(),
        )
        .on_hover_text(tip);
    if response.is_pointer_button_down_on() {
        ui.painter()
            .rect_filled(cell.shrink(3.0), 8.0, theme::KEYHI);
    }
    icons::paint(ui, cell.center(), 10.0, icon, theme::DIM);
    response
}

impl OnScreenKeyboard {
    /// One hand and key size on the left, hide on the right.
    pub(super) fn tools(&mut self, ui: &mut Ui, strip: Rect) {
        let size = vec2(52.0, strip.height());
        let one_hand = Rect::from_min_size(strip.min, size);
        let key_size = one_hand.translate(vec2(size.x, 0.0));
        let hide = Rect::from_min_size(strip.right_top() - vec2(size.x, 0.0), size);
        let one_hand_tip = tr("One hand: left, right or full width");
        if tool_button(ui, one_hand, Icon::OneHanded, one_hand_tip).clicked() {
            self.preferences.dock = self.preferences.dock.next();
        }
        if tool_button(ui, key_size, Icon::KeySize, tr("Smaller or bigger keys")).clicked() {
            self.preferences.size = self.preferences.size.next();
        }
        if tool_button(ui, hide, Icon::HideKeyboard, tr("Hide the keyboard")).clicked() {
            self.hidden = true;
        }
    }
}
