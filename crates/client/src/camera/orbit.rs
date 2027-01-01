//! How far behind the player the game's camera hangs. While they stand and look around, it goes round them: every place of
//! it, so many metres on the way it looks and a little aside, is theirs.

use std::collections::VecDeque;

use model::Camera;
use serde::{Deserialize, Serialize};

/// A look around is told by so many turns of the camera, of about three degrees at least; one too long is no one's.
const LOOK: usize = 12;
const LONGEST: usize = 40;
const TURN: f32 = 0.05;
/// How much of a circle they must cover: some fifty degrees.
const SPREAD: f64 = 0.06;
/// Metres: a mount's camera hangs that far, and one over a shoulder that much aside.
const FURTHEST: f64 = 16.;
const ASIDE: f64 = 1.5;
/// Metres the places may be off one point, and the share of the distance.
const OFF: (f64, f64) = (0.05, 0.03);
/// One look around may be round something else, as an enemy locked on: most of the last ones tell.
const LOOKS: usize = 5;
const AGREE: usize = 3;
const ALIKE: f32 = 0.5;
/// Metres between the places of two looks.
const APART: f64 = 3.;

/// Where the player is from the camera, in metres: on the way it looks, and to its right.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Hang {
    pub behind: f32,
    pub aside: f32,
}

impl Hang {
    pub fn near(self, other: Self, metres: f32) -> bool {
        (self.behind - other.behind).abs() < metres && (self.aside - other.aside).abs() < metres
    }
}

pub struct Orbit {
    looks: VecDeque<Camera>,
    /// With the player's place, in metres.
    told: VecDeque<(Hang, [f64; 3])>,
    known: bool,
}

impl Orbit {
    /// `known`: it was told before.
    pub fn new(known: bool) -> Self {
        Self { looks: VecDeque::new(), told: VecDeque::new(), known }
    }

    /// How the camera hangs, once the looks around agree.
    pub fn add(&mut self, camera: Camera) -> Option<Hang> {
        if let Some(last) = self.looks.back() {
            let apart = |a: [f32; 3], b: [f32; 3]| (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f32>().sqrt();
            let turned = apart(camera.forward, last.forward);
            if turned < TURN {
                // They walk: more than the turn alone takes the furthest camera.
                if apart(camera.at, last.at) > (0.3 + turned * FURTHEST as f32) * camera.metre() {
                    self.looks.clear();
                }
                return None;
            }
        }
        self.looks.push_back(camera);
        if self.looks.len() < LOOK {
            return None;
        }
        let Some((hang, place)) = around(self.looks.make_contiguous()) else {
            if self.looks.len() == LONGEST {
                self.looks.pop_front();
            }
            return None;
        };
        self.looks.clear();
        let there = |last: [f64; 3]| (0..3).map(|i| (place[i] - last[i]).powi(2)).sum::<f64>() < APART * APART;
        // A fight round one enemy is one look, however long: only the first word is taken from a single place.
        if self.known && self.told.back().is_some_and(|(_, last)| there(*last)) {
            self.told.pop_back();
        }
        self.told.push_back((hang, place));
        if self.told.len() > LOOKS {
            self.told.pop_front();
        }
        let agree = |hang: Hang| self.told.iter().filter(|(told, _)| told.near(hang, ALIKE)).count();
        let found = self.told.iter().rev().map(|(hang, _)| *hang).find(|&hang| agree(hang) >= AGREE);
        self.known |= found.is_some();
        found
    }
}

/// Least squares: the distance and the way aside that bring every place to one point, and that point.
fn around(looks: &[Camera]) -> Option<(Hang, [f64; 3])> {
    let metre = f64::from(looks[0].metre());
    let share = 1. / looks.len() as f64;
    let middle = |of: fn(&Camera) -> [f32; 3]| -> [f64; 3] {
        std::array::from_fn(|i| looks.iter().map(|look| f64::from(of(look)[i])).sum::<f64>() * share)
    };
    let (at, ahead, aside) = (middle(|look| look.at), middle(|look| look.forward), middle(|look| look.right));
    let from = |of: [f32; 3], middle: [f64; 3]| -> [f64; 3] { std::array::from_fn(|i| f64::from(of[i]) - middle[i]) };
    let ways = |look: &Camera| (from(look.at, at), from(look.forward, ahead), from(look.right, aside));
    let dot = |a: [f64; 3], b: [f64; 3]| (a[0] * b[0] + a[1] * b[1] + a[2] * b[2]) * share;
    let [mut ff, mut fr, mut rr, mut fc, mut rc] = [0.; 5];
    for (c, f, r) in looks.iter().map(ways) {
        ff += dot(f, f);
        fr += dot(f, r);
        rr += dot(r, r);
        fc += dot(f, c);
        rc += dot(r, c);
    }
    let whole = ff * rr - fr * fr;
    if ff < SPREAD || whole < SPREAD * SPREAD / 4. {
        return None;
    }
    let (on, by) = ((fr * rc - rr * fc) / whole, (fr * fc - ff * rc) / whole);
    let to = |(c, f, r): ([f64; 3], [f64; 3], [f64; 3])| -> [f64; 3] { std::array::from_fn(|i| (c[i] + on * f[i] + by * r[i]) / metre) };
    let off = looks.iter().map(|look| to(ways(look))).map(|left| dot(left, left)).sum::<f64>().sqrt();
    let (on, by) = (on / metre, by / metre);
    let sound = (-0.3..=FURTHEST).contains(&on) && by.abs() <= ASIDE && off <= OFF.0 + OFF.1 * on.abs();
    sound.then(|| (Hang { behind: on.max(0.) as f32, aside: by as f32 }, to((at, ahead, aside))))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The camera at `yaw`, `behind` metres back and `aside` to the right of a player at `at`; its near plane tells the
    /// metre.
    fn camera(at: [f32; 2], yaw: f32, behind: f32, aside: f32, near: f32) -> Camera {
        let ((sin, cos), metre) = (yaw.sin_cos(), if near > 0.5 { 100. } else { 1. });
        let (forward, right) = ([cos * 0.95, sin * 0.95, -0.31], [sin, -cos, 0.]);
        let place = |i: usize, base: f32| (base - forward[i] * behind + right[i] * aside) * metre;
        Camera { at: [place(0, at[0]), place(1, at[1]), place(2, 1.7)], forward, right, up: 2, near }
    }

    fn told(cameras: impl Iterator<Item = Camera>) -> Option<Hang> {
        let mut orbit = Orbit::new(false);
        cameras.filter_map(|camera| orbit.add(camera)).last()
    }

    #[test]
    fn a_look_around_tells_how_far_the_camera_hangs() {
        for (behind, aside, near) in [(4., 0.6, 0.1), (3.2, -0.5, 10.), (0., 0., 0.1), (9., 0., 10.)] {
            for turn in [0.02, 0.06, 0.3] {
                let told = told((0..300).map(|i| camera([812., -40.], i as f32 * turn, behind, aside, near))).unwrap();
                assert!(told.near(Hang { behind, aside: -aside }, 0.1), "{behind}, {aside}: {told:?}");
            }
        }
    }

    #[test]
    fn a_walk_a_drive_round_and_a_small_turn_tell_nothing() {
        let walk = (0..200).map(|i| camera([i as f32 * 0.25, 0.], (i as f32 * 0.09).sin(), 4., 0.5, 0.1));
        assert_eq!(told(walk), None);
        let drive = (0..200).map(|i| {
            let way = i as f32 * 0.06;
            camera([way.sin() * 30., -way.cos() * 30.], way, 6., 0., 0.1)
        });
        assert_eq!(told(drive), None);
        let small = (0..200).map(|i| camera([0.; 2], if i % 2 == 0 { 0. } else { 0.1 }, 4., 0.5, 0.1));
        assert_eq!(told(small), None);
    }

    #[test]
    fn a_fight_round_an_enemy_does_not_undo_what_is_known() {
        let mut orbit = Orbit::new(false);
        let mut look = |at: [f32; 2], behind: f32, turns: usize| {
            (0..turns).filter_map(|i| orbit.add(camera(at, i as f32 * 0.09, behind, 0.5, 0.1))).last().map(|hang| hang.behind.round())
        };
        assert_eq!(look([0.; 2], 4., 60), Some(4.));
        assert_ne!(look([5., 0.], 11., 400), Some(11.));
        // Zoomed out: it hangs so wherever they look around.
        assert_ne!(look([20., 0.], 7., 60), Some(7.));
        look([30., 0.], 7., 60);
        assert_eq!(look([40., 0.], 7., 60), Some(7.));
    }
}
