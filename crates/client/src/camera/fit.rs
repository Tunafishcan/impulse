//! How the camera's coordinates lie on the trainer's, told from where both have the player: an engine may keep a place with
//! other axes, signs or units than a trainer reads it with.

use std::collections::VecDeque;

use model::Frame;
use serde::{Deserialize, Serialize};

const ORDERS: [[usize; 3]; 6] = [[0, 1, 2], [0, 2, 1], [1, 0, 2], [2, 1, 0], [1, 2, 0], [2, 0, 1]];
/// Metres and centimetres.
const UNITS: [f64; 3] = [1., 100., 0.01];
/// Enough of them to outvote a cutscene's camera, few enough to see the player move.
const KEPT: usize = 24;
const LEAST: usize = 5;
/// The camera hangs behind the player, so no fit is exact: a simpler one this many times worse still counts as good.
const SLACK: f64 = 2.;
/// A fit this near, as a share of the way to the world's zero, is no accident.
const NEAR: f64 = 0.25;

/// `camera[i] = game[axes[i]] * scale[i]`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Fit {
    axes: [usize; 3],
    scale: [f64; 3],
    /// How far the camera was from the player when this was told.
    arm: f64,
}

impl Fit {
    /// A damaged file may hold anything.
    pub(super) fn is_sound(&self) -> bool {
        Frame::are_axes(self.axes) && self.scale.iter().all(|scale| scale.is_normal()) && self.arm.is_finite()
    }

    pub fn to_camera(&self, game: [f64; 3]) -> [f32; 3] {
        self.camera(game).map(|at| at as f32)
    }

    pub fn to_game(&self, camera: [f32; 3]) -> [f64; 3] {
        let mut game = [0.; 3];
        (0..3).for_each(|i| game[self.axes[i]] = f64::from(camera[i]) / self.scale[i]);
        game
    }

    fn camera(&self, game: [f64; 3]) -> [f64; 3] {
        [0, 1, 2].map(|i| game[self.axes[i]] * self.scale[i])
    }

    /// What a unit along each of the camera's axes counts, by what one along each of the game's does.
    pub fn counts(&self, game: [f64; 3]) -> [f32; 3] {
        [0, 1, 2].map(|i| (game[self.axes[i]] / self.scale[i].abs()) as f32)
    }

    /// A way in the camera's coordinates as the trainer tells places, as long.
    pub fn way(&self, camera: [f32; 3]) -> [f64; 3] {
        let mut way = [0.; 3];
        (0..3).for_each(|i| way[self.axes[i]] = f64::from(camera[i]) * self.scale[i].signum());
        way
    }

    /// The simplest first: as it is, then axes swapped, then turned round, then other units.
    fn all() -> impl Iterator<Item = Self> {
        let mut signs: Vec<[f64; 3]> = (0..8).map(|bits| [0, 1, 2].map(|i| if bits >> i & 1 == 1 { -1. } else { 1. })).collect();
        signs.sort_by_key(|signs| signs.iter().filter(|sign| **sign < 0.).count());
        UNITS.into_iter().flat_map(move |unit| {
            signs.clone().into_iter().flat_map(move |signs| ORDERS.map(|axes| Self { axes, scale: signs.map(|sign| sign * unit), arm: 0. }))
        })
    }
}

/// Where the trainer had the player and where the camera was then, the last `KEPT` times.
#[derive(Default)]
pub struct Fitting(VecDeque<([f64; 3], [f32; 3])>);

impl Fitting {
    pub fn add(&mut self, game: [f64; 3], camera: [f32; 3]) {
        if self.0.len() == KEPT {
            self.0.pop_front();
        }
        self.0.push_back((game, camera));
    }

    /// `held` goes on while the camera is about as near as it was: where an axis is near zero, a wrong sign may look even
    /// better. `None`: not enough seen, or the camera's world is not the trainer's.
    pub fn fit(&self, held: Option<Fit>) -> Option<Fit> {
        if self.0.len() < LEAST || held.as_ref().is_some_and(|held| self.off(held) <= held.arm * SLACK) {
            return held;
        }
        let far = self.middle(|(_, camera)| length(camera.map(f64::from)));
        let all: Vec<_> = Fit::all().map(|fit| Fit { arm: self.off(&fit), ..fit }).collect();
        let best = all.iter().map(|fit| fit.arm).min_by(f64::total_cmp).filter(|best| *best <= far * NEAR);
        let stays = |held: &Fit| self.off(held) <= held.arm.max(best.unwrap_or_default()) * SLACK;
        if held.as_ref().is_some_and(stays) {
            return held;
        }
        let Some(best) = best else { return held.filter(|_| self.0.len() < KEPT) };
        all.into_iter().find(|fit| fit.arm <= best * SLACK)
    }

    /// How far from the camera `fit` puts the player, along the axes the trainer tells: some leave out the height.
    pub fn off(&self, fit: &Fit) -> f64 {
        self.middle(|(game, camera)| {
            let at = fit.camera(*game);
            length([0, 1, 2].map(|i| if at[i].is_finite() { at[i] - f64::from(camera[i]) } else { 0. }))
        })
    }

    /// The median, which a few odd moments do not move: a teleport, a cutscene.
    fn middle(&self, of: impl Fn(&([f64; 3], [f32; 3])) -> f64) -> f64 {
        let mut all = [0.; KEPT];
        let all = &mut all[..self.0.len()];
        all.iter_mut().zip(&self.0).for_each(|(at, seen)| *at = of(seen));
        all.sort_unstable_by(f64::total_cmp);
        all.get(all.len() / 2).copied().unwrap_or_default()
    }
}

fn length(way: [f64; 3]) -> f64 {
    way.iter().map(|along| along * along).sum::<f64>().sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn way(told: Option<Fit>) -> Option<Fit> {
        told.map(|fit| Fit { arm: 0., ..fit })
    }

    /// A walk seen by a camera 4 behind the player and 2 above.
    fn walk(fit: Fit, unit: f64) -> Fitting {
        let mut fitting = Fitting::default();
        for step in 0..12 {
            let (at, turn) = (f64::from(step) * 7., f64::from(step));
            let game = [900. + at, 35. + at / 10., -410. + at * 2.];
            let camera = fit.camera(game);
            let hang = [4. * turn.sin(), 2., 4. * turn.cos()].map(|along| along * unit);
            fitting.add(game, [0, 1, 2].map(|i| (camera[i] + hang[i]) as f32));
        }
        fitting
    }

    #[test]
    fn any_axes_signs_and_units_are_told_from_a_walk() {
        for fit in Fit::all() {
            let told = walk(fit, fit.scale[0].abs()).fit(None).unwrap();
            assert_eq!(way(Some(told)), Some(fit));
        }
    }

    #[test]
    fn a_way_goes_back_as_places_came() {
        for fit in Fit::all() {
            let way = [0.6, 0., -0.8];
            let told = fit.way(fit.camera(way).map(|along| (along / fit.scale[0].abs()) as f32));
            assert!((0..3).all(|i| (told[i] - way[i]).abs() < 1e-6), "{fit:?}: {told:?}");
        }
    }

    #[test]
    fn a_way_is_as_long_counted_along_the_cameras_axes() {
        for fit in Fit::all() {
            let (way, ground) = ([3., 70., -4.], [1., 0., 1.]);
            let (camera, counts) = (fit.camera(way), fit.counts(ground));
            let long = length([0, 1, 2].map(|i| camera[i] * f64::from(counts[i])));
            assert!((long - 5.).abs() < 1e-4, "{fit:?}: {long}");
        }
    }

    #[test]
    fn a_place_goes_there_and_back() {
        for fit in Fit::all() {
            let place = [812.5, -40.25, 3096.];
            let back = fit.to_game(fit.to_camera(place));
            assert!((0..3).all(|i| (back[i] - place[i]).abs() < 1e-3), "{fit:?}: {back:?}");
        }
    }

    #[test]
    fn a_cutscene_does_not_end_the_fit() {
        let fit = Fit { axes: [0, 2, 1], scale: [1., -1., 1.], arm: 0. };
        let mut fitting = walk(fit, 1.);
        for _ in 0..8 {
            fitting.add([950., 40., -300.], [-5000., 80., 12.]);
        }
        assert_eq!(way(fitting.fit(None)), Some(fit));
    }

    #[test]
    fn a_held_fit_outlives_an_axis_near_zero_and_ends_in_another_world() {
        let held = Some(Fit { axes: [0, 1, 2], scale: [1., 1., 1.], arm: 4. });
        let mut fitting = Fitting::default();
        for step in 0..KEPT {
            fitting.add([500. + step as f64, 80., 2.], [500. + step as f32, 80., -2.]);
            assert_eq!(fitting.fit(held), held);
        }
        for _ in 0..KEPT {
            fitting.add([100., 20., 300.], [7000., -2500., 90.]);
        }
        assert_eq!(fitting.fit(held), None);
    }

    #[test]
    fn a_sign_guessed_wrong_near_zero_is_put_right_by_a_climb() {
        let mut fitting = Fitting::default();
        let mut told = None;
        for step in 0..KEPT {
            let up = if step < LEAST { 1. } else { 40. };
            fitting.add([500. + step as f64, up, 80.], [504. + step as f32, -up as f32, 80.]);
            told = fitting.fit(told);
            assert!(step + 1 != LEAST || way(told) == Fit::all().next());
        }
        assert_eq!(way(told), Some(Fit { axes: [0, 1, 2], scale: [1., -1., 1.], arm: 0. }));
    }

    #[test]
    fn a_held_fit_that_still_fits_is_kept_as_told() {
        for fit in Fit::all() {
            let fitting = walk(fit, fit.scale[0].abs());
            let told = fitting.fit(None);
            assert_eq!(fitting.fit(told), told, "{fit:?}");
        }
    }

    #[test]
    fn the_middle_of_a_full_window_ignores_the_odd_ones() {
        let mut fitting = Fitting::default();
        for step in 0..KEPT * 2 {
            let off = if step % 3 == 0 { 9000. } else { step as f32 };
            fitting.add([0.; 3], [off, 0., 0.]);
        }
        assert_eq!(fitting.0.len(), KEPT);
        assert_eq!(fitting.middle(|(_, camera)| f64::from(camera[0])), 43.);
    }

    #[test]
    fn a_trainer_with_no_height_fits_by_the_ground() {
        let fit = Fit { axes: [0, 2, 1], scale: [1., 1., -1.], arm: 0. };
        let mut fitting = walk(fit, 1.);
        fitting.0.iter_mut().for_each(|(game, _)| game[2] = f64::NAN);
        assert_eq!(way(fitting.fit(None)), Some(fit));
    }

    #[test]
    fn another_world_or_too_little_seen_fits_nothing() {
        let mut fitting = Fitting::default();
        for step in 0..LEAST {
            assert_eq!(fitting.fit(None), None);
            fitting.add([100. + step as f64, 20., 300.], [7000., -2500., 90. + step as f32]);
        }
        assert_eq!(fitting.fit(None), None);
    }

    #[test]
    fn on_level_ground_near_zero_the_simplest_wins() {
        let mut fitting = Fitting::default();
        for step in 0..LEAST {
            fitting.add([500. + step as f64, 0., 80.], [500. + step as f32, 1.7, 80.]);
        }
        assert_eq!(way(fitting.fit(None)), Fit::all().next());
    }
}
