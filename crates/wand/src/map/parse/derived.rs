//! How the game lies on a map whose provider does not tell: by its pins that have both places, on the picture and in the
//! game. They are drawn by hand, and a few on insets, so what half of them agree on counts.

use model::{Frame, Pin, Point};

type Place = ([f64; 3], Point);

/// Fewer could agree by accident.
const LEAST: usize = 12;
const TRIES: usize = 300;
/// Pins a try is judged by.
const JUDGES: usize = 200;
/// How near its place half of the pins must be drawn, as a share of the way across all of them.
const NEAR: f64 = 0.005;
/// Those off by so many times the median do not count in the end.
const FAR: f64 = 3.;

pub(super) fn frame(pins: &[Pin]) -> Option<Frame> {
    let places: Vec<Place> = pins.iter().filter_map(|pin| Some((pin.position?, pin.at))).collect();
    if places.len() < LEAST {
        return None;
    }
    // A stride of their own, not the source's: its pins may take turns between the ground and an inset.
    let judges: Vec<Place> = (0..places.len().min(JUDGES)).map(|at| places[at * 7_919 % places.len()]).collect();
    let ways = [[0, 1, 2], [0, 2, 1], [1, 2, 0]].into_iter().flat_map(|axes| [(axes, true), (axes, false)]);
    let tries = ways.flat_map(|way| (0..TRIES).map(move |index| (way, index)));
    let guess = tries.filter_map(|((axes, mirrored), index)| {
        // Two pins tell a frame; the strides pair near and far ones alike.
        let pair = [index * 7_919, index * 104_729 + places.len() / 2 + 1].map(|at| places[at % places.len()]);
        let frame = Frame::laid(axes, mirrored, &pair)?;
        Some((off(&frame, &judges), mirrored, frame))
    });
    let (mut near, mirrored, mut frame) = guess.min_by(|a, b| a.0.total_cmp(&b.0))?;
    for _ in 0..3 {
        let agree: Vec<Place> = places.iter().filter(|place| drawn_off(&frame, place) <= near * FAR).copied().collect();
        frame = Frame::laid(frame.axes, mirrored, &agree)?;
        near = off(&frame, &places);
    }
    let across = |of: fn(&Point) -> f64| {
        let (least, most) =
            places.iter().map(|(_, at)| of(at)).fold((f64::MAX, f64::MIN), |(least, most), at| (least.min(at), most.max(at)));
        most - least
    };
    (near <= NEAR * across(|at| at.x).hypot(across(|at| at.y))).then_some(frame)
}

/// The median of how far off their places the pins are drawn.
fn off(frame: &Frame, places: &[Place]) -> f64 {
    let mut all: Vec<f64> = places.iter().map(|place| drawn_off(frame, place)).collect();
    let middle = all.len() / 2;
    *all.select_nth_unstable_by(middle, f64::total_cmp).1
}

fn drawn_off(frame: &Frame, (position, at): &Place) -> f64 {
    let lies = frame.to_map(*position);
    (lies.x - at.x).hypot(lies.y - at.y)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DRAWN: Frame = Frame { axes: [0, 2, 1], origin: Point { x: 1.1e6, y: 2.4e6 }, scale: (430., -430.), turn: -0.79, metre: 1. };

    /// Every fifth is drawn on an inset, the rest within a couple of metres.
    fn pins(count: usize) -> Vec<Pin> {
        let pin = |index: usize| {
            let [a, b, c] = [2_654_435_761, 1_597_334_677, 3_812_015_801].map(|by: usize| (index * by % 4_000) as f64);
            let mut at = DRAWN.to_map([a, c / 40., b]);
            at.x += if index.is_multiple_of(5) { c * 900. } else { c / 5. };
            Pin {
                id: index.to_string(),
                at,
                name: String::new(),
                description: String::new(),
                group: (0, 0),
                image: None,
                video: None,
                position: Some([a, c / 40., b]),
                level: None,
            }
        };
        (0..count).map(pin).collect()
    }

    #[test]
    fn pins_tell_how_a_turned_picture_lies_whatever_is_on_its_insets() {
        let frame = frame(&pins(400)).unwrap();
        assert_eq!(frame.axes, DRAWN.axes);
        for position in [[0., 0., 0.], [3_900., 20., 100.]] {
            let (told, drawn) = (frame.to_map(position), DRAWN.to_map(position));
            assert!((told.x - drawn.x).hypot(told.y - drawn.y) < 430. * 4., "{told:?} {drawn:?}");
        }
    }

    #[test]
    fn pins_that_do_not_agree_or_are_few_tell_nothing() {
        let mut lost = pins(400);
        for (index, pin) in lost.iter_mut().enumerate() {
            pin.at = Point { x: (index * 7_919 % 1_000) as f64, y: (index * 104_729 % 1_000) as f64 };
        }
        assert_eq!(frame(&lost), None);
        assert_eq!(frame(&pins(LEAST - 1)), None);
    }
}
