//! How a game's coordinates lie on the plane of its map.

use crate::Point;

/// Units across the plane of a game that counts in centimetres, at least: half a kilometre. In metres no map is that wide.
const CENTIMETRES: f64 = 5e4;

/// How the game's coordinates lie on the map plane.
#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    /// The game axes that run along the plane's x, along its y, and up: a permutation of 0, 1, 2.
    pub axes: [usize; 3],
    /// Where the game's zero lies.
    pub origin: Point,
    /// Plane units per game unit along x and y; never zero.
    pub scale: (f64, f64),
    /// How far the picture is turned from there about the game's zero, clockwise, in radians.
    pub turn: f64,
    /// Game units in one: engines count in metres or in centimetres.
    pub metre: f64,
}

impl Frame {
    /// Whether these are three axes, as kept in a file.
    pub fn are_axes(axes: [usize; 3]) -> bool {
        (0..3).all(|axis| axes.contains(&axis))
    }

    /// A picture that is not turned; its width tells the metre.
    pub const fn straight(axes: [usize; 3], origin: Point, scale: (f64, f64)) -> Self {
        let metre = if scale.0.abs() * CENTIMETRES < 1. { 100. } else { 1. };
        Self { axes, origin, scale, turn: 0., metre }
    }

    /// The frame that lays the game's places on their points of the plane best: one scale, any turn. `mirrored`: the
    /// second axis runs up the plane.
    pub fn laid(axes: [usize; 3], mirrored: bool, places: &[([f64; 3], Point)]) -> Option<Self> {
        let sign = if mirrored { -1. } else { 1. };
        let pairs = || places.iter().map(|(at, point)| ([at[axes[0]], at[axes[1]] * sign], [point.x, point.y]));
        let share = 1. / places.len() as f64;
        let add = |sum: [f64; 2], at: [f64; 2]| [sum[0] + at[0] * share, sum[1] + at[1] * share];
        let (from, to) = pairs().fold(([0.; 2], [0.; 2]), |(from, to), (at, point)| (add(from, at), add(to, point)));
        // Least squares on complex numbers: the turn and the scale are one factor.
        let (mut along, mut across, mut spread) = (0., 0., 0.);
        for (at, point) in pairs() {
            let ([u, v], [x, y]) = ([at[0] - from[0], at[1] - from[1]], [point[0] - to[0], point[1] - to[1]]);
            along += u * x + v * y;
            across += u * y - v * x;
            spread += u * u + v * v;
        }
        let (scale, turn) = (along.hypot(across) / spread, across.atan2(along));
        let frame = Self { turn, ..Self::straight(axes, Point { x: 0., y: 0. }, (scale, scale * sign)) };
        let zero = frame.turned(from[0] * scale, from[1] * scale);
        scale.is_normal().then_some(Self { origin: Point { x: to[0] - zero.0, y: to[1] - zero.1 }, ..frame })
    }

    fn turned(&self, x: f64, y: f64) -> (f64, f64) {
        let (sin, cos) = self.turn.sin_cos();
        (x * cos - y * sin, x * sin + y * cos)
    }

    /// `turned` back, in game units along each axis.
    fn unturned(&self, x: f64, y: f64) -> (f64, f64) {
        let (x, y) = Self { turn: -self.turn, ..self.clone() }.turned(x, y);
        (x / self.scale.0, y / self.scale.1)
    }

    pub fn to_map(&self, position: [f64; 3]) -> Point {
        let (x, y) = self.turned(position[self.axes[0]] * self.scale.0, position[self.axes[1]] * self.scale.1);
        Point { x: self.origin.x + x, y: self.origin.y + y }
    }

    /// Where a pin at `at` of the picture is to the player: a catalog may draw one tens of metres off its `position`.
    pub fn lies(&self, at: Point, position: Option<[f64; 3]>) -> Point {
        position.map_or(at, |position| self.to_map(position))
    }

    /// `height` is the game's up coordinate, which the plane does not hold.
    pub fn to_game(&self, at: Point, height: f64) -> [f64; 3] {
        let (x, y) = self.unturned(at.x - self.origin.x, at.y - self.origin.y);
        let mut position = [0.; 3];
        position[self.axes[0]] = x;
        position[self.axes[1]] = y;
        position[self.axes[2]] = height;
        position
    }

    pub fn height(&self, position: [f64; 3]) -> f64 {
        position[self.axes[2]]
    }

    /// What a game unit along each axis adds to a way along the ground, in metres.
    pub fn ground(&self) -> [f64; 3] {
        std::array::from_fn(|axis| if axis == self.axes[2] { 0. } else { 1. / self.metre })
    }

    /// From one point of the plane to another along the ground, in metres.
    pub fn apart(&self, from: Point, to: Point) -> f64 {
        self.apart_squared(from, to).sqrt()
    }

    /// `apart` squared: enough to rank by. The axes may differ in scale, so a way on the plane tells no distance.
    pub fn apart_squared(&self, from: Point, to: Point) -> f64 {
        let (x, y) = self.unturned(to.x - from.x, to.y - from.y);
        (x * x + y * y) / (self.metre * self.metre)
    }

    /// So many metres along the plane's x.
    pub fn span(&self, metres: f64) -> f64 {
        metres * self.metre * self.scale.0.abs()
    }

    /// Where a way in the game goes on the plane, clockwise from its up, in radians. `None` for one steeper than 45°.
    pub fn bearing(&self, way: [f64; 3]) -> Option<f64> {
        let [x, y, up] = self.axes.map(|axis| way[axis]);
        let (right, down) = self.turned(x * self.scale.0, y * self.scale.1);
        (x.hypot(y) > up.abs()).then(|| right.atan2(-down))
    }

    /// `position`, `by` game units higher.
    pub fn raised(&self, mut position: [f64; 3], by: f64) -> [f64; 3] {
        position[self.axes[2]] += by;
        position
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_frame_maps_both_ways_through_swapped_axes() {
        let frame = Frame::straight([2, 0, 1], Point { x: 0.5, y: 0.25 }, (0.001, -0.002));
        let position = [40., 7., -100.];
        let at = frame.to_map(position);
        assert!((at.x - 0.4).abs() < 1e-12 && (at.y - 0.17).abs() < 1e-12, "{at:?}");
        assert_eq!(frame.height(position), 7.);
        let back = frame.to_game(at, 7.);
        assert!(back.iter().zip(position).all(|(got, want)| (got - want).abs() < 1e-9), "{back:?}");
    }

    #[test]
    fn a_way_is_a_bearing_on_the_plane_unless_it_is_steep() {
        let frame = Frame::straight([0, 2, 1], Point { x: 0.5, y: 0.5 }, (0.001, -0.001));
        let near = |way, angle: f64| frame.bearing(way).is_some_and(|told| (told - angle).abs() < 1e-12);
        assert!(near([0., 0., 1.], 0.) && near([1., 0.2, 0.], std::f64::consts::FRAC_PI_2));
        assert_eq!(frame.bearing([0.5, -0.8, 0.]), None);
    }

    #[test]
    fn distances_go_by_each_axis_scale_however_the_picture_is_turned() {
        for turn in [0., 0.7, -2.] {
            let frame = Frame { turn, ..Frame::straight([2, 0, 1], Point { x: 0.5, y: 0.25 }, (0.001, -0.002)) };
            let here = frame.to_map([0.; 3]);
            for at in [[60., 5., 0.], [0., -9., -60.], [36., 0., 48.]] {
                assert!((frame.apart(here, frame.to_map(at)) - 60.).abs() < 1e-9, "{turn}: {at:?}");
            }
        }
    }

    #[test]
    fn a_metre_is_told_by_the_units_across_the_plane() {
        let across = |units: f64| Frame::straight([0, 1, 2], Point { x: 0.5, y: 0.5 }, (1. / units, -1. / units));
        for (units, metre) in [(3_519., 1.), (23_925., 1.), (425_979., 100.), (881_461., 100.)] {
            let frame = across(units);
            assert_eq!(frame.metre, metre);
            assert!((frame.span(200.) * units - 200. * metre).abs() < 1e-6);
            assert_eq!(frame.ground(), [1. / metre, 1. / metre, 0.]);
        }
    }

    #[test]
    fn a_frame_is_told_by_places_however_the_picture_is_turned() {
        for (turn, mirrored) in [(0., true), (-0.785, true), (2.5, false), (-3., true)] {
            let sign = if mirrored { -1. } else { 1. };
            let frame = Frame { axes: [0, 2, 1], origin: Point { x: 0.4, y: 0.7 }, scale: (2e-4, 2e-4 * sign), turn, metre: 1. };
            let places = [[10., 5., 20.], [900., 7., -300.], [-450., 1., 610.]].map(|at| (at, frame.to_map(at)));
            for told in [&places[..2], &places[..]] {
                let laid = Frame::laid(frame.axes, mirrored, told).unwrap();
                let at = [1234., 0., -987.];
                let (want, got) = (frame.to_map(at), laid.to_map(at));
                assert!((want.x - got.x).hypot(want.y - got.y) < 1e-12, "{frame:?}: {laid:?}");
                let back = laid.to_game(got, 0.);
                assert!((0..3).all(|axis| (back[axis] - at[axis]).abs() < 1e-6), "{back:?}");
            }
        }
        assert_eq!(Frame::laid([0, 1, 2], true, &[([1.; 3], Point { x: 0., y: 0. }); 2]), None, "one place twice");
    }

    #[test]
    fn a_turned_picture_turns_bearings_and_keeps_distances() {
        let frame =
            Frame { axes: [0, 1, 2], origin: Point { x: 0., y: 0. }, scale: (1e-3, -1e-3), turn: std::f64::consts::FRAC_PI_2, metre: 1. };
        let north = frame.bearing([0., 1., 0.]).unwrap();
        assert!((north - std::f64::consts::FRAC_PI_2).abs() < 1e-9, "{north}");
        assert!((frame.apart(frame.to_map([0.; 3]), frame.to_map([30., 40., 0.])) - 50.).abs() < 1e-6);
    }
}
