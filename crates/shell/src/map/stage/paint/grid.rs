//! The ground of a map with no picture: a grid of metres, tens, hundreds and so on from its middle, the finest that reads.

use client::map::own::ACROSS;
use gpui_kit::{PathBuilder, Window, hsla, px};
use model::{Map, Point};

use super::place;
use crate::map::stage::{Stage, camera::Camera};

/// View pixels between the finest lines, at least.
const APART: f64 = 14.;
/// The finest lines come in as they part; each tenth is as strong as lines get.
const FAINTEST: f32 = 0.025;
const STRONGEST: f32 = 0.09;

/// So long on the plane, also of a map that has not begun.
pub(super) fn metres(map: &Map, count: f64) -> f64 {
    map.frame.as_ref().map_or(count / ACROSS, |frame| frame.span(count))
}

/// The finest lines' step, in metres: 10 to a whole power.
fn step(pixels_per_metre: f64) -> f64 {
    10f64.powi((APART / pixels_per_metre).log10().ceil() as i32)
}

impl Stage {
    pub(super) fn paint_grid(&self, map: &Map, camera: &Camera, window: &mut Window) {
        let (area, origin, metre) = (self.size(), self.bounds.origin, metres(map, 1.));
        let ((wide, high), Point { x, y }) = (camera.reach(area), camera.center);
        let upright = camera.angle() == 0.;
        let at = |x: f64, y: f64| {
            let (x, y) = camera.to_view(Point { x, y }, area);
            // Between two pixels a line would smear over both.
            place(origin, if upright { (x.floor() + 0.5, y.floor() + 0.5) } else { (x, y) })
        };
        let finest = step(metre * camera.span);
        let parted = ((finest * metre * camera.span / APART).log10() as f32).clamp(0., 1.);
        for (every, alpha) in [(finest, FAINTEST + (STRONGEST - FAINTEST) * parted), (finest * 10., STRONGEST)] {
            let apart = every * metre;
            let lines = |middle: f64, reach: f64| {
                let (low, high) = ((middle - reach).max(0.), (middle + reach).min(1.));
                let (first, last) = (((low - 0.5) / apart).ceil() as i64, ((high - 0.5) / apart).floor() as i64);
                (first..=last).map(move |line| 0.5 + line as f64 * apart)
            };
            let mut path = PathBuilder::stroke(px(1.));
            for x in lines(x, wide) {
                path.move_to(at(x, (y - high).max(0.)));
                path.line_to(at(x, (y + high).min(1.)));
            }
            for y in lines(y, high) {
                path.move_to(at((x - wide).max(0.), y));
                path.line_to(at((x + wide).min(1.), y));
            }
            if let Ok(path) = path.build() {
                window.paint_path(path, hsla(0., 0., 1., alpha));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::step;

    #[test]
    fn the_finest_lines_are_a_round_step_that_reads() {
        assert_eq!([20., 1.4, 1.3, 0.14, 0.001].map(step), [1., 10., 100., 100., 100_000.]);
    }
}
