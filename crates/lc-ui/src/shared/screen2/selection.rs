//! Screen 2's header: what is selected with every attribute's value, the panel that
//! opens under it with big sliders, and the six encoders.

use super::*;

/// Screen 2's header as in the prototype: what is selected, then every attribute's value.
/// Every cell is a button: tap to open its pad, drag sideways to turn it like an encoder.
pub(super) fn selection(ui: &mut Ui, engine: &mut Engine, open: Option<Pad>) -> Option<Pad> {
    let cell_count = (ATTRIBUTES.len() + 1) as f32;
    let mut cells = HeaderCells {
        open,
        // Each cell costs its margins, the separator and the spacing around it.
        width: ((ui.available_width() - 64.0) / cell_count - 58.0).clamp(48.0, 150.0),
        tapped: None,
    };
    cells
        .cell(ui, Pad::Sel, |ui| what_is_selected(ui, engine))
        .on_hover_text(tr("Tap to select fixtures"));
    // Saturation is in the colour picker (D161), so it has no cell of its own.
    let shown: Vec<(usize, &lc_model::AttributeInfo)> = ATTRIBUTES
        .iter()
        .enumerate()
        .filter(|(_, attr)| attr.attr != lc_model::Attribute::Sat)
        .filter(|(_, attr)| selection_has(engine, attr.attr))
        .collect();
    for (attr_index, attr) in shown {
        let response = cells
            .cell(ui, Pad::Attribute(attr_index), |ui| {
                attribute_value(ui, engine, attr);
            })
            .on_hover_text(format!(
                "{}: tap to set, drag sideways or wheel to turn",
                attr.name
            ));
        let steps = f64::from((response.drag_delta().x / 6.0).round())
            + crate::shell::keys::turn(ui, &response);
        if steps != 0.0 {
            engine.encoder(attr.attr, steps);
        }
    }
    cells
        .cell(ui, Pad::Effect, |ui| effects_running(ui, engine))
        .on_hover_text(tr("Effects: tap to turn them on or off on the selection"));
    ui.separator();
    reset_button(ui, engine);
    cells.tapped
}

/// Whether a selected fixture can do this, so a par shows no pan and tilt: it is aimed by
/// hand in Scenery (Zyad, 24 Dec). With nothing selected every attribute shows.
fn selection_has(engine: &Engine, attr: lc_model::Attribute) -> bool {
    let selection = &engine.programmer.selection;
    selection.is_empty()
        || selection.iter().any(|id| {
            engine
                .show
                .fixture(*id)
                .and_then(|fixture| engine.show.fixture_type(&fixture.kind))
                .is_some_and(|kind_type| kind_type.has(attr))
        })
}

/// The cells of the header: which one is open, how wide they are, and which was tapped.
struct HeaderCells {
    open: Option<Pad>,
    width: f32,
    tapped: Option<Pad>,
}

impl HeaderCells {
    /// One cell with a separator after it; the open one is filled, a hovered one outlined.
    fn cell(&mut self, ui: &mut Ui, pad: Pad, add: impl FnOnce(&mut Ui)) -> egui::Response {
        let is_open = self.open == Some(pad);
        let fill = if is_open {
            theme::PANEL2
        } else {
            Color32::TRANSPARENT
        };
        let response = Frame::new()
            .inner_margin(Margin::symmetric(10, 4))
            .corner_radius(6)
            .fill(fill)
            .show(ui, |ui| {
                ui.set_width(self.width);
                ui.vertical(add);
            })
            .response
            .interact(Sense::click_and_drag());
        if response.hovered() && !is_open {
            let outline = Stroke::new(1.0, LINE);
            ui.painter()
                .rect_stroke(response.rect, 6.0, outline, egui::StrokeKind::Inside);
        }
        if response.clicked() {
            self.tapped = Some(pad);
        }
        if pad != Pad::Effect {
            ui.separator();
        }
        response
    }
}

/// "None", "12 fixtures", or one fixture's own name in its own colour with its notes
/// (fixture personalities).
fn what_is_selected(ui: &mut Ui, engine: &Engine) {
    // Never broken over lines ("fixtu res" in a narrow panel).
    ui.add(egui::Label::new(dim(tr("Selection")).small()).wrap_mode(egui::TextWrapMode::Extend));
    let selection = engine.programmer.selection.as_slice();
    let only_fixture = match selection {
        [id] => engine.show.fixture(*id),
        _ => None,
    };
    let text = match (selection, only_fixture) {
        ([], _) => tr("None").to_owned(),
        ([_], Some(fixture)) => fixture.name.clone(),
        ([id], None) => format!("Fixture {id}"),
        _ => format!("{} fixtures", selection.len()),
    };
    let colour = only_fixture
        .and_then(|fixture| fixture.tag)
        .map_or(theme::SEL, |[r, g, b]| Color32::from_rgb(r, g, b));
    ui.set_max_width(180.0);
    let name = RichText::new(text).font(theme::head(18.0)).color(colour);
    ui.add(egui::Label::new(name).truncate());
    let notes = only_fixture.map(|fixture| fixture.notes.as_str());
    if let Some(notes) = notes.filter(|notes| !notes.is_empty()) {
        let first_line = notes.lines().next().unwrap_or_default();
        ui.add(egui::Label::new(dim(first_line).small()).truncate())
            .on_hover_text(notes);
    }
}

/// An attribute's icon and value; the colour cell shows the colour itself. Red when the
/// value is in the programmer.
fn attribute_value(ui: &mut Ui, engine: &Engine, attr: &lc_model::AttributeInfo) {
    let (value, in_programmer) = value(engine, attr);
    let colour_now = (attr.attr == lc_model::Attribute::Hue)
        .then(|| lc_widgets::colour::now(engine))
        .flatten();
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover());
    let text = match colour_now {
        Some((hue, saturation)) => {
            let swatch = lc_widgets::colour::of(hue, saturation);
            ui.painter()
                .circle(rect.center(), 9.0, swatch, Stroke::new(1.0, INK));
            format!("{hue:.0}° {saturation:.0}%")
        }
        None => {
            icons::draw(ui, rect, icons::attr(attr.attr), INK);
            value_text(attr, value)
        }
    };
    let text_colour = if in_programmer { PROG } else { INK };
    ui.label(
        RichText::new(text)
            .font(theme::head(16.0))
            .color(text_colour),
    );
}

/// Effects on the selection (D120): how many run in the programmer.
fn effects_running(ui: &mut Ui, engine: &Engine) {
    let parts = &engine.programmer.parts;
    let running = parts.iter().filter(|part| part.fx.is_some()).count();
    icons::show(ui, Icon::Wave, DIM).on_hover_text(tr("Effects"));
    let (text, colour) = if running == 0 {
        (tr("Off").to_owned(), INK)
    } else {
        (format!("{running} on"), FX)
    };
    ui.label(RichText::new(text).font(theme::head(16.0)).color(colour));
}

/// Reset (D136, D143): back to the scene that plays or is being edited; Undo brings it back.
fn reset_button(ui: &mut Ui, engine: &mut Engine) {
    let programmer = &engine.programmer;
    let has_something = !(programmer.values.is_empty()
        && programmer.parts.is_empty()
        && programmer.selection.is_empty());
    let reset = tr("Reset: back to the scene");
    let button = ui.add_enabled_ui(has_something, |ui| {
        icons::button(ui, Icon::ClearAll, reset, has_something, PROG)
    });
    if button.inner.clicked() {
        engine.clear_all();
    }
}

/// The six encoders on the wing: a knob (drag or wheel to turn, D156), its icon and value, − and +.
pub(super) fn encoders(ui: &mut Ui, engine: &mut Engine) {
    egui::Grid::new("encoders")
        .spacing([10.0, 6.0])
        .show(ui, |ui| {
            for row in ATTRIBUTES.chunks(3) {
                for attr in row {
                    ui.vertical_centered(|ui| {
                        ui.set_width(70.0);
                        encoder(ui, engine, attr);
                    });
                }
                ui.end_row();
            }
        });
}

fn encoder(ui: &mut Ui, engine: &mut Engine, attr: &lc_model::AttributeInfo) {
    let (value, in_programmer) = value(engine, attr);
    let (knob, response) = ui.allocate_exact_size(Vec2::splat(44.0), Sense::drag());
    let response = response.on_hover_text(format!("{}: drag or wheel", attr.name));
    let turned = value.unwrap_or(0.0) / (attr.max - attr.min);
    paint_knob(ui, knob.center(), turned);
    let dragged = response.drag_delta();
    let steps = f64::from(((dragged.x - dragged.y) / 6.0).round())
        + crate::shell::keys::turn(ui, &response);
    if steps != 0.0 {
        engine.encoder(attr.attr, steps);
    }
    let (icon_place, _) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover());
    icons::draw(ui, icon_place, icons::attr(attr.attr), INK);
    let text_colour = if in_programmer { PROG } else { DIM };
    ui.label(
        RichText::new(value_text(attr, value))
            .small()
            .color(text_colour),
    )
    .on_hover_text(attr.name);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        for (label, step) in [(tr("−"), -1.0), (tr("+"), 1.0)] {
            let button = egui::Button::new(label).min_size(Vec2::new(32.0, 30.0));
            if ui.add(button).clicked() {
                engine.encoder(attr.attr, step);
            }
        }
    });
}

/// A round knob with a pointer; `turned` is how far round it is, 0 to 1, from the top.
fn paint_knob(ui: &Ui, centre: egui::Pos2, turned: f64) {
    let painter = ui.painter();
    painter.circle(centre, 21.0, theme::KEY, Stroke::new(2.0, LINE));
    let angle = (turned * std::f64::consts::TAU) as f32 - std::f32::consts::FRAC_PI_2;
    let pointer = Vec2::angled(angle);
    painter.line_segment(
        [centre + pointer * 9.0, centre + pointer * 18.0],
        Stroke::new(3.0, BRAND),
    );
}

/// The panel under the top bar; returns true when it should close.
pub(super) fn top_pad(ui: &mut Ui, engine: &mut Engine, pad: Pad) -> bool {
    let close = pad_heading(ui, engine, pad);
    match pad {
        // Shown by App::effect_pad, which needs the app's effect tabs.
        Pad::Effect => {}
        Pad::Sel => {
            egui::ScrollArea::vertical()
                .max_height(260.0)
                .show(ui, |ui| groups(ui, engine));
        }
        Pad::Attribute(attr_index) => attribute_pad(ui, engine, &ATTRIBUTES[attr_index]),
    }
    close
}

/// The pad's title, with Done and, for the selection, Clear. True when Done was tapped.
fn pad_heading(ui: &mut Ui, engine: &mut Engine, pad: Pad) -> bool {
    let mut close = false;
    ui.horizontal(|ui| {
        let title = match pad {
            Pad::Sel => tr("Select fixtures"),
            Pad::Attribute(attr_index) => ATTRIBUTES[attr_index].name,
            Pad::Effect => tr("Effects"),
        };
        ui.label(RichText::new(title).font(theme::head(16.0)));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            close = btn(ui, tr("Done"), false, BRAND).clicked();
            if pad == Pad::Sel
                && !engine.programmer.selection.is_empty()
                && btn(ui, tr("Clear"), false, PROG).clicked()
            {
                engine.select(Vec::new());
            }
        });
    });
    close
}

/// A big slider for the attribute; for colour, one picker for colour and saturation
/// together (D161) with the colour buttons beside it.
fn attribute_pad(ui: &mut Ui, engine: &mut Engine, attr: &lc_model::AttributeInfo) {
    if engine.programmer.selection.is_empty() {
        ui.label(RichText::new(tr("Select fixtures first: tap Selection")).color(PROG));
        return;
    }
    if attr.attr != lc_model::Attribute::Hue {
        slider(ui, engine, attr);
        return;
    }
    let ids = engine.programmer.selection.clone();
    ui.horizontal_top(|ui| {
        lc_widgets::colour::picker(ui, engine, 220.0);
        ui.vertical(|ui| colours(ui, engine, &ids));
    });
}

/// A big slider with − and + for one attribute of the selection, in the programmer.
pub(super) fn slider(ui: &mut Ui, engine: &mut Engine, attr: &lc_model::AttributeInfo) {
    if engine.programmer.selection.is_empty() {
        ui.label(dim(tr("Select fixtures first")));
        return;
    }
    let (value, _) = value(engine, attr);
    let mut x = value.unwrap_or(attr.min);
    let before = x;
    ui.horizontal(|ui| {
        if btn(ui, tr("−"), false, BRAND).clicked() {
            x -= attr.step * 5.0;
        }
        ui.spacing_mut().slider_width = (ui.available_width() - 160.0).max(120.0);
        ui.add(
            egui::Slider::new(&mut x, attr.min..=attr.max)
                .suffix(attr.unit)
                .fixed_decimals(0),
        );
        if btn(ui, tr("+"), false, BRAND).clicked() {
            x += attr.step * 5.0;
        }
    });
    let x = if attr.wrap {
        x.rem_euclid(attr.max + 1.0)
    } else {
        x.clamp(attr.min, attr.max)
    };
    if (x - before).abs() > f64::EPSILON {
        let ids = engine.programmer.selection.clone();
        engine.set_attr(&ids, attr.attr, x);
    }
}
