//! Which picture belongs to a name, an attribute, a key, a stage piece or a fixture.

use eframe::egui::ImageSource;

/// The logo and the welcome pictures, for the screens outside this crate (the `svg!` paths
/// are relative to this file, so they can't be used from another crate).
pub fn named(name: &str) -> ImageSource<'static> {
    match name {
        "logo-mark" => svg!("logo-mark"),
        "logo-word" => svg!("logo-word"),
        "welcome-open" => svg!("welcome-open"),
        "welcome-example" => svg!("welcome-example"),
        _ => svg!("welcome-scratch"),
    }
}

/// The prototype's icon for an attribute (Dimmer, Pan, Tilt, Colour, Saturation, Zoom).
#[must_use]
pub fn attr(attr_kind: lc_model::Attribute) -> ImageSource<'static> {
    use lc_model::Attribute;
    match attr_kind {
        Attribute::Dim => svg!("attr-dim"),
        Attribute::Pan => svg!("attr-pan"),
        Attribute::Tilt => svg!("attr-tilt"),
        Attribute::Hue => svg!("attr-hue"),
        Attribute::Sat => svg!("attr-sat"),
        Attribute::Zoom => svg!("attr-zoom"),
    }
}

/// The prototype's icon for a programmer key; None for keys that show their digit or sign.
#[must_use]
pub fn key(key_kind: lc_engine::Key) -> Option<ImageSource<'static>> {
    use lc_engine::Key;
    Some(match key_kind {
        Key::Thru => svg!("key-thru"),
        Key::Full => svg!("key-full"),
        Key::Group => svg!("key-group"),
        Key::Store => svg!("key-store"),
        Key::Update => svg!("key-update"),
        Key::Delete => svg!("key-delete"),
        Key::Highlight => svg!("key-highlight"),
        Key::Undo => svg!("key-undo"),
        Key::Clear => svg!("key-clear"),
        Key::Enter => svg!("key-enter"),
        _ => return None,
    })
}

/// The prototype's picture of a scenery piece.
#[must_use]
pub fn piece(piece_kind: lc_model::PieceKind) -> ImageSource<'static> {
    use lc_model::PieceKind;
    match piece_kind {
        PieceKind::Deck => svg!("scenery-deck"),
        PieceKind::Truss => svg!("scenery-truss"),
        PieceKind::Wall => svg!("scenery-wall"),
        PieceKind::Stairs => svg!("scenery-stairs"),
        PieceKind::Speaker => svg!("scenery-speaker"),
        PieceKind::Person => svg!("scenery-person"),
        PieceKind::Curtain => svg!("scenery-curtain"),
        PieceKind::Chairs => svg!("scenery-chairs"),
        PieceKind::Bar => svg!("scenery-bar"),
        PieceKind::Table => svg!("scenery-table"),
        PieceKind::Desk => svg!("scenery-desk"),
        PieceKind::Pillar => svg!("scenery-pillar"),
    }
}

/// The prototype's picture of a fixture type, by the built-in type it looks like.
#[must_use]
pub fn fixture(look: &str) -> ImageSource<'static> {
    match look {
        "wash" => svg!("fixture-wash"),
        "beam" => svg!("fixture-beam"),
        "par" => svg!("fixture-par"),
        "bar" => svg!("fixture-bar"),
        "profile" => svg!("fixture-profile"),
        "fresnel" => svg!("fixture-fresnel"),
        "strobe" => svg!("fixture-strobe"),
        "blinder" => svg!("fixture-blinder"),
        "laser" => svg!("fixture-laser"),
        "hazer" => svg!("fixture-hazer"),
        "fog" => svg!("fixture-fog"),
        _ => svg!("fixture-spot"),
    }
}
