//! Small pictures next to a pin or in its place: PIN THERE's ring and what to hold for the keys.

use std::sync::Arc;

use gpui_kit::{App, RenderImage};

use crate::map::markers::{
    MarkerPalette,
    svg::{TextRun, picture},
};

/// Of PIN THERE's ring, seen on snow and in the dark: one of its edge, one of its line and the one in the middle.
pub(super) fn dot(which: usize, scale: f32, cx: &App) -> Option<Arc<RenderImage>> {
    let accent = MarkerPalette::of(cx).accent;
    let (side, circles) = match which {
        0 => (8., r##"<circle r="3.5" fill="#0b0d12" fill-opacity="0.4"/>"##.to_owned()),
        1 => (5., format!(r##"<circle r="1.75" fill="#{accent:06x}"/>"##)),
        _ => (9., r##"<circle r="4" fill="#0b0d12" fill-opacity="0.7"/><circle r="2.5" fill="#fff"/>"##.to_owned()),
    };
    picture([side / -2., side / -2., side, side], &circles, scale, cx)
}

/// What to hold for the keys of the pin aimed at, faint.
pub(super) fn hold(keys: &str, scale: f32, cx: &App) -> Option<Arc<RenderImage>> {
    let words = TextRun { text: keys.into(), size: 11., weight: "600", opacity: 0.8, left: 6. };
    let (width, height) = ((words.width(cx)? + 12.).ceil(), 18.);
    let plate = format!(r##"<rect width="{width}" height="{height}" rx="4" fill="#080b12" fill-opacity="0.6"/>{}"##, words.svg(height));
    picture([0., 0., width, height], &plate, scale, cx)
}
