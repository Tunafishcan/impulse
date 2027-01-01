//! Autofind: a pin is found once the player came up to it, over and under it too far away.

use std::time::{Duration, Instant};

use model::Map;
use serde::{Deserialize, Serialize};

use super::{
    Pinned, Place, plane,
    route::course,
    state::{Saved, pack_of},
};

/// What the user may pick for `Settings::within`, in metres.
pub const WITHIN: [u8; 6] = [2, 3, 5, 10, 15, 25];

/// How long the player stays at a pin of no known height: a flight over it takes less.
pub const STAY: Duration = Duration::from_secs(2);

/// One for all games.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub on: bool,
    /// Metres, one of `WITHIN`.
    pub within: u8,
}

impl Default for Settings {
    fn default() -> Self {
        Self { on: false, within: 5 }
    }
}

/// A pin around the player.
pub struct Near {
    pub place: Place,
    metres: f64,
    /// The metres count the height too.
    exact: bool,
}

/// The pins twice `within` metres around the player. The user's own are left to them: they mark places to come back to.
pub fn around(map: &Map, saved: &Saved, player: [f64; 3], height: bool, within: u8) -> Vec<Near> {
    let Some(frame) = &map.frame else { return Vec::new() };
    let (here, reach) = (frame.to_map(player), 2. * f64::from(within));
    let near = |at, position, place: &dyn Fn() -> Place| {
        if frame.apart_squared(here, frame.lies(at, position)) > reach * reach {
            return None;
        }
        let way = course(frame, player, height, at, position);
        let metres = way.distance.hypot(way.rise.unwrap_or(0.));
        (metres <= reach).then(|| Near { place: place(), metres, exact: way.rise.is_some() })
    };
    let pins = map.pins.iter().enumerate().filter_map(|(at, pin)| near(pin.at, pin.position, &|| Place::Map(at)));
    let marks = saved.pins().filter(|pin| pack_of(&pin.id).is_some() || pin.stands_for().is_some());
    pins.chain(marks.filter_map(|pin| near(plane(pin.at), pin.position_on(map), &|| Place::Mine(pin.id.clone())))).collect()
}

/// The unfound pins the player is at.
#[derive(Default)]
pub struct Visits(Vec<Visit>);

struct Visit {
    pin: Pinned,
    /// Since when; `None`: done with until the player comes again.
    since: Option<Instant>,
}

impl Visits {
    /// Of the unfound pins `near`, those found now.
    pub fn come(&mut self, map: &Map, near: &[Near], within: u8, now: Instant) -> Vec<Pinned> {
        let at = |near: &Near| near.metres <= within.into();
        self.0.retain(|visit| near.iter().any(|near| visit.pin.is(map, &near.place) && (visit.since.is_none() || at(near))));
        let mut found = Vec::new();
        for near in near.iter().filter(|near| at(near)) {
            let visit = self.visit(map, near, Some(now));
            if visit.since.take_if(|since| near.exact || now - *since >= STAY).is_some() {
                found.push(visit.pin.clone());
            }
        }
        found
    }

    /// Whether a pin waits for the player to stay.
    pub fn waits(&self) -> bool {
        self.0.iter().any(|visit| visit.since.is_some())
    }

    /// The user changed what is found or shown: what is `near` and new was not come up to.
    pub fn skip(&mut self, map: &Map, near: &[Near], within: u8) {
        for near in near.iter().filter(|near| near.metres <= within.into()) {
            self.visit(map, near, None);
        }
    }

    fn visit(&mut self, map: &Map, near: &Near, since: Option<Instant>) -> &mut Visit {
        let at = self.0.iter().position(|visit| visit.pin.is(map, &near.place)).unwrap_or_else(|| {
            self.0.push(Visit { pin: near.place.pinned(map), since });
            self.0.len() - 1
        });
        &mut self.0[at]
    }
}

#[cfg(test)]
mod tests {
    use model::{Frame, Point};

    use super::*;
    use crate::map::state::tests::{map, pin};

    const WITHIN: u8 = 5;

    /// A metre is a thousandth of the picture; the third axis is up.
    fn field(pins: &[(&str, [f64; 3], bool)]) -> Map {
        let frame = Frame { metre: 1., ..Frame::straight([0, 1, 2], Point { x: 0., y: 0. }, (1e-3, 1e-3)) };
        let pins = pins.iter().map(|&(id, at, tells)| {
            let mut pin = pin(id);
            (pin.at, pin.position) = (frame.to_map(at), tells.then_some(at));
            pin
        });
        Map { pins: pins.collect(), frame: Some(frame), ..map() }
    }

    fn names(found: Vec<Pinned>) -> Vec<String> {
        let name = |(Pinned::Map(id) | Pinned::Mine(id)): Pinned| id.to_string();
        found.into_iter().map(name).collect()
    }

    #[test]
    fn a_pin_is_found_from_its_side_and_not_from_above() {
        let map = field(&[("chest", [100., 0., 10.], true), ("far", [200., 0., 10.], true)]);
        let (mut visits, now) = (Visits::default(), Instant::now());
        let mut come = |player| names(visits.come(&map, &around(&map, &Saved::default(), player, true, WITHIN), WITHIN, now));
        assert!(come([100., 0., 40.]).is_empty());
        assert!(come([92., 0., 10.]).is_empty());
        assert_eq!(come([97., 0., 12.]), ["chest"]);
    }

    #[test]
    fn a_pin_of_no_known_height_is_found_only_by_who_stays() {
        let map = field(&[("chest", [100., 0., 0.], false)]);
        let (mut visits, start) = (Visits::default(), Instant::now());
        let mut come = |x: f64, seconds: f64| {
            let near = around(&map, &Saved::default(), [x, 0., 40.], true, WITHIN);
            !visits.come(&map, &near, WITHIN, start + Duration::from_secs_f64(seconds)).is_empty()
        };
        // Over it and gone, then back.
        assert_eq!([come(97., 0.), come(103., 0.5), come(107., 2.5)], [false; 3]);
        assert_eq!([come(101., 3.), come(100., 4.)], [false; 2]);
        assert!(come(100., 5.), "the player stood still");
    }

    #[test]
    fn a_pin_made_unfound_on_the_spot_stays_so_until_the_player_comes_again() {
        let map = field(&[("chest", [100., 0., 0.], true)]);
        let (mut visits, now) = (Visits::default(), Instant::now());
        let near = |x| around(&map, &Saved::default(), [x, 0., 0.], true, WITHIN);
        assert_eq!(names(visits.come(&map, &near(100.), WITHIN, now)), ["chest"]);
        // Found, it is not among the unfound any more.
        assert!(visits.come(&map, &[], WITHIN, now).is_empty());
        visits.skip(&map, &near(100.), WITHIN);
        assert!([100., 108., 100.].into_iter().all(|x| visits.come(&map, &near(x), WITHIN, now).is_empty()));
        assert!(visits.come(&map, &near(120.), WITHIN, now).is_empty());
        assert_eq!(names(visits.come(&map, &near(100.), WITHIN, now)), ["chest"]);
    }
}
