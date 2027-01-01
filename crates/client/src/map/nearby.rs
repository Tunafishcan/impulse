//! Which pin the player came near, and what the Nearby toast does about it.

use std::time::Duration;

use model::{Frame, Point};
use serde::{Deserialize, Serialize};

/// What the user may pick for `Settings::hide_after`, in seconds; 0 keeps the popup.
pub const HIDE_AFTER: [u8; 4] = [0, 5, 10, 30];

/// What the user may pick for `Settings::radius`, in metres.
pub const RADII: [u16; 5] = [10, 25, 50, 100, 200];

/// The Nearby toast's choices, one for all games.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub picture: bool,
    pub description: bool,
    /// The MARK FOUND key's hint.
    pub hotkey: bool,
    /// Seconds the toast's popup shows over the game, one of `HIDE_AFTER`; 0 while its pin is near.
    pub hide_after: u8,
    /// Metres, one of `RADII`.
    pub radius: u16,
}

impl Default for Settings {
    fn default() -> Self {
        Self { picture: true, description: true, hotkey: true, hide_after: 10, radius: 25 }
    }
}

impl Settings {
    pub fn hide_after(&self) -> Option<Duration> {
        (self.hide_after > 0).then(|| Duration::from_secs(self.hide_after.into()))
    }
}

/// The closest of `pins` within `radius` metres of `here` that `keep` takes; `keep` is asked only of those that could win.
pub fn nearest<T>(
    frame: &Frame,
    here: Point,
    radius: f64,
    pins: impl IntoIterator<Item = (Point, T)>,
    keep: impl Fn(&T) -> bool,
) -> Option<T> {
    let mut best = None;
    let mut bound = radius * radius;
    for (at, pin) in pins {
        let distance = frame.apart_squared(here, at);
        if distance <= bound && keep(&pin) {
            (best, bound) = (Some(pin), distance);
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_closest_kept_pin_within_the_radius_wins_by_metres_not_by_the_picture() {
        // North is drawn twice as long as east.
        let frame = Frame::straight([0, 1, 2], Point { x: 0.5, y: 0.5 }, (1e-4, -2e-4));
        let [here, far, east, north] = [[0.; 3], [500., 500., 0.], [20., 0., 0.], [0., 15., 0.]].map(|at| frame.to_map(at));
        let pins = [(far, 'f'), (east, 'e'), (north, 'n')];
        assert_eq!(nearest(&frame, here, 25., pins, |_| true), Some('n'));
        assert_eq!(nearest(&frame, here, 25., pins, |&pin| pin != 'n'), Some('e'));
        assert_eq!(nearest(&frame, here, 14., pins, |_| true), None);
    }

    #[test]
    fn no_seconds_means_the_toast_stays() {
        let hide = |hide_after| Settings { hide_after, ..Settings::default() }.hide_after();
        assert_eq!(hide(0), None);
        assert_eq!(hide(30), Some(Duration::from_secs(30)));
    }

    #[test]
    fn an_older_file_without_the_choices_gets_the_defaults() {
        let read: Settings = serde_json::from_str(r#"{"picture":false}"#).unwrap();
        assert_eq!(read, Settings { picture: false, ..Settings::default() });
    }
}
