//! One page of a PDF and the PDF file itself: text, lines, boxes and circles, written
//! without a PDF library.

use super::{HEIGHT, MARGIN, WIDTH};
use crate::{tr, trf};
use std::fmt::Write as _;

/// A page being drawn: PDF drawing commands, with y measured down from the top.
#[derive(Default)]
pub(super) struct Page {
    pub(super) title: String,
    pub(super) ops: String,
}

impl Page {
    pub(super) fn text(&mut self, x: f64, y: f64, size: f64, bold: bool, text: &str) {
        let font = if bold { "F2" } else { "F1" };
        let _ = writeln!(
            self.ops,
            "BT /{font} {size:.1} Tf {x:.2} {:.2} Td {} Tj ET",
            HEIGHT - y,
            pdf_string(text)
        );
    }

    /// Text that ends at `x`.
    pub(super) fn text_right(&mut self, x: f64, y: f64, size: f64, bold: bool, text: &str) {
        self.text(x - text_width(text, size, bold), y, size, bold, text);
    }

    pub(super) fn text_centre(&mut self, x: f64, y: f64, size: f64, bold: bool, text: &str) {
        self.text(x - text_width(text, size, bold) / 2.0, y, size, bold, text);
    }

    /// Grey from 0 (black) to 1 (white) for lines and fills.
    pub(super) fn grey(&mut self, stroke: f64, fill: f64) {
        let _ = writeln!(self.ops, "{stroke:.2} G {fill:.2} g");
    }

    pub(super) fn line(&mut self, from: [f64; 2], to: [f64; 2], width: f64) {
        let _ = writeln!(
            self.ops,
            "{width:.2} w {:.2} {:.2} m {:.2} {:.2} l S",
            from[0],
            HEIGHT - from[1],
            to[0],
            HEIGHT - to[1]
        );
    }

    /// A box from its top-left corner; filled and/or outlined.
    pub(super) fn rect(&mut self, at: [f64; 2], size: [f64; 2], fill: bool, stroke: bool) {
        let paint = match (fill, stroke) {
            (true, true) => "B",
            (true, false) => "f",
            _ => "S",
        };
        let _ = writeln!(
            self.ops,
            "0.6 w {:.2} {:.2} {:.2} {:.2} re {paint}",
            at[0],
            HEIGHT - at[1] - size[1],
            size[0],
            size[1]
        );
    }

    /// A circle from four Bézier curves, filled and outlined.
    pub(super) fn circle(&mut self, centre: [f64; 2], radius: f64) {
        let (x, y) = (centre[0], HEIGHT - centre[1]);
        let k = radius * 0.552_284_75;
        let _ = writeln!(
            self.ops,
            "0.8 w {:.2} {y:.2} m {:.2} {:.2} {:.2} {:.2} {x:.2} {:.2} c {:.2} {:.2} {:.2} {:.2} {:.2} {y:.2} c {:.2} {:.2} {:.2} {:.2} {x:.2} {:.2} c {:.2} {:.2} {:.2} {:.2} {:.2} {y:.2} c B",
            x + radius,
            x + radius,
            y + k,
            x + k,
            y + radius,
            y + radius,
            x - k,
            y + radius,
            x - radius,
            y + k,
            x - radius,
            x - radius,
            y - k,
            x - k,
            y - radius,
            y - radius,
            x + k,
            y - radius,
            x + radius,
            y - k,
            x + radius,
        );
    }
}

/// Helvetica's average character width, as a part of the font size: close enough to fit
/// text into a column.
pub(super) fn text_width(text: &str, size: f64, bold: bool) -> f64 {
    let chars = text.chars().count() as f64;
    chars * size * if bold { 0.58 } else { 0.53 }
}

/// Cut text to fit `width`, ending in an ellipsis.
pub(super) fn fit(text: &str, width: f64, size: f64, bold: bool) -> String {
    if text_width(text, size, bold) <= width {
        return text.to_owned();
    }
    let mut out: String = text.to_owned();
    while !out.is_empty() && text_width(&out, size, bold) + size * 0.6 > width {
        out.pop();
    }
    out.trim_end().to_owned() + "…"
}

/// A PDF string in WinAnsi: Latin letters with accents, dashes and quotes as they are,
/// anything else as a question mark.
pub(super) fn pdf_string(text: &str) -> String {
    let mut out = String::from("(");
    for char in text.chars() {
        let code: u32 = match char {
            '€' => 0x80,
            '…' => 0x85,
            '–' => 0x96,
            '—' => 0x97,
            '‘' => 0x91,
            '’' => 0x92,
            '“' => 0x93,
            '”' => 0x94,
            '•' => 0x95,
            other if (' '..='~').contains(&other) || ('\u{a0}'..='\u{ff}').contains(&other) => {
                u32::from(other)
            }
            _ => u32::from('?'),
        };
        match code {
            0x28 | 0x29 | 0x5c => {
                out.push('\\');
                out.push(char::from_u32(code).unwrap_or('?'));
            }
            0x20..=0x7e => out.push(char::from_u32(code).unwrap_or('?')),
            _ => {
                let _ = write!(out, "\\{code:03o}");
            }
        }
    }
    out.push(')');
    out
}

/// The whole file: a header and footer on every page, the pages, the two fonts.
pub(super) fn pdf(show_name: &str, saved: &str, pages: Vec<Page>) -> Vec<u8> {
    let count = pages.len();
    let mut objects: Vec<String> = vec![
        "<< /Type /Catalog /Pages 2 0 R >>".into(),
        String::new(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".into(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>"
            .into(),
    ];
    let mut kids = Vec::new();
    for (index, mut page) in pages.into_iter().enumerate() {
        page.grey(0.0, 0.0);
        page.text(MARGIN, 44.0, 18.0, true, &fit(show_name, 420.0, 18.0, true));
        page.text_right(WIDTH - MARGIN, 44.0, 14.0, true, &page.title.clone());
        page.grey(0.5, 0.0);
        page.line([MARGIN, 56.0], [WIDTH - MARGIN, 56.0], 0.8);
        let footer = if saved.is_empty() {
            "Zcenery".to_owned()
        } else {
            format!("Zcenery · {} {saved}", tr("saved"))
        };
        page.grey(0.0, 0.35);
        page.text(MARGIN, HEIGHT - 22.0, 8.0, false, &footer);
        page.text_right(
            WIDTH - MARGIN,
            HEIGHT - 22.0,
            8.0,
            false,
            &trf("Page {} of {}", &[&(index + 1), &count]),
        );
        let content = objects.len() + 2;
        objects.push(format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {WIDTH} {HEIGHT}] /Resources << /Font << /F1 3 0 R /F2 4 0 R >> >> /Contents {content} 0 R >>"
        ));
        kids.push(format!("{} 0 R", objects.len()));
        objects.push(format!(
            "<< /Length {} >>\nstream\n{}endstream",
            page.ops.len(),
            page.ops
        ));
    }
    objects[1] = format!(
        "<< /Type /Pages /Kids [{}] /Count {count} >>",
        kids.join(" ")
    );
    // The text is ASCII with octal escapes, so lengths in bytes are lengths in chars.
    let mut out = String::from("%PDF-1.4\n");
    let mut offsets = Vec::new();
    for (index, object) in objects.iter().enumerate() {
        offsets.push(out.len());
        let _ = write!(out, "{} 0 obj\n{object}\nendobj\n", index + 1);
    }
    let xref = out.len();
    let _ = write!(out, "xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1);
    for offset in offsets {
        let _ = writeln!(out, "{offset:010} 00000 n ");
    }
    let _ = write!(
        out,
        "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
        objects.len() + 1
    );
    out.into_bytes()
}
