//! How far above or below the player a pin near them is: an arrow and the metres under its tip.

use gpui_kit::{App, SharedString, Window, point, px, rgb};
use model::{Frame, Map, Point};

use super::label::{LabelStyle, text};
use crate::map::stage::{PaintLook, Stage, camera::Camera};

// Metres: pins this near get the mark, and none for a smaller difference.
const NEAR: f64 = 50.;
const LEVEL: f64 = 2.;
// Under the tip, clear of the marker.
const BELOW: f32 = 8.;

impl Stage {
    /// `places`: where pins lie on the plane and in the game. Only while the layer is on and the trainer tells the
    /// player's height.
    pub(super) fn paint_rises(
        &mut self,
        map: &Map,
        places: impl Iterator<Item = (Point, [f64; 3])>,
        camera: &Camera,
        look: &PaintLook,
        window: &mut Window,
        cx: &mut App,
    ) {
        let board = self.board.read(cx);
        let (Some(frame), Some(player)) = (&map.frame, board.standing().filter(|_| board.saved.view().look.rises)) else {
            return;
        };
        let style = LabelStyle { height: look.count_size, color: rgb(look.palette.light).into(), shadow: true };
        let (ground, area, origin) = ((frame.to_map(player), frame.height(player)), self.size(), self.bounds.origin);
        for (at, position) in places {
            let Some(rise) = rise(frame, ground, position) else { continue };
            let label = self.shown.rises.entry(rise).or_insert_with(|| label(rise)).clone();
            let (x, y) = camera.to_view(at, area);
            text(label, origin + point(px(x as f32), px(y as f32 + BELOW)), style, look, window, cx);
        }
    }
}

/// The rise as shown, in metres: whole below a thousand, by the hundred above; `None` near level or far.
fn rise(frame: &Frame, (at_player, height): (Point, f64), position: [f64; 3]) -> Option<i64> {
    let at = frame.to_map(position);
    let rise = (frame.height(position) - height) / frame.metre;
    if frame.apart(at_player, at) > NEAR || rise.abs() < LEVEL {
        return None;
    }
    let shown = if rise.abs() < 1000. { rise.round() as i64 } else { (rise / 100.).round() as i64 * 100 };
    Some(shown).filter(|shown| *shown != 0)
}

fn label(rise: i64) -> SharedString {
    let (arrow, size) = (if rise > 0 { '▲' } else { '▼' }, rise.unsigned_abs());
    if size < 1000 { format!("{arrow}{size}") } else { format!("{arrow}{:.1}k", size as f64 / 1000.) }.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_near_pin_shows_its_rise_and_a_far_or_level_one_none() {
        // 10 km of metres; z is up.
        let frame = Frame::straight([0, 1, 2], Point { x: 0.5, y: 0.5 }, (1e-4, 1e-4));
        let ground = (Point { x: 0.5, y: 0.5 }, 10.);
        assert_eq!(rise(&frame, ground, [10., 0., 22.4]), Some(12));
        assert_eq!(rise(&frame, ground, [10., 0., -1490.]), Some(-1500));
        assert_eq!(rise(&frame, ground, [10., 0., 11.]), None);
        assert_eq!(rise(&frame, ground, [1000., 0., 50.]), None);
        let long = Frame::straight([0, 1, 2], Point { x: 0.5, y: 0.5 }, (1e-4, 3e-4));
        assert_eq!(rise(&long, ground, [0., 40., 22.]), Some(12), "far on the picture, near on the ground");
        assert_eq!((label(12), label(-1500)), (SharedString::from("▲12"), SharedString::from("▼1.5k")));
    }
}
