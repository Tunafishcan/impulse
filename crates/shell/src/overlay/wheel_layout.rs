//! The wheel's painted and selectable area, in logical pixels.

use std::f32::consts::{PI, TAU};

pub(super) const SIDE: f32 = 260.;
pub(super) const OUTER: f32 = 126.;
pub(super) const INNER: f32 = 48.;
const GAP: f32 = 2.;

#[derive(Clone, Copy)]
pub(super) struct Sector {
    pub center: f32,
    half: f32,
}

pub(super) fn sectors(count: usize) -> impl Iterator<Item = Sector> {
    let share = TAU / count.max(1) as f32;
    (0..count).map(move |i| Sector { center: i as f32 * share, half: share / 2. })
}

impl Sector {
    pub fn whole(self) -> bool {
        self.half == PI
    }

    // The straight sides leave a constant gap, wider in angle near the hub.
    pub fn half_at(self, radius: f32) -> f32 {
        if self.whole() { PI } else { self.half - (GAP / radius).asin() }
    }
}

pub(super) fn pick([x, y]: [f32; 2], count: usize) -> Option<usize> {
    let radius = x.hypot(y);
    if !(INNER..=OUTER).contains(&radius) {
        return None;
    }
    let angle = x.atan2(-y);
    sectors(count).position(|sector| {
        let offset = (angle - sector.center + PI).rem_euclid(TAU) - PI;
        offset.abs() <= sector.half_at(radius)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_ring_picks_clockwise_from_the_top() {
        let picks = |count| [[0., -80.], [80., 10.], [-5., 80.], [-80., -10.], [10., -40.], [100., 90.]].map(|at| pick(at, count));
        assert_eq!(picks(4), [Some(0), Some(1), Some(2), Some(3), None, None]);
        assert_eq!(picks(3), [Some(0), Some(1), Some(2), Some(2), None, None]);
        assert_eq!(picks(1), [Some(0), Some(0), Some(0), Some(0), None, None]);
        assert_eq!(picks(0), [None; 6]);
    }

    #[test]
    fn gaps_are_dead_at_both_edges_but_a_single_sector_has_no_seam() {
        for x in [50., 125.] {
            assert_eq!([-3., -1., 0., 1., 3.].map(|y| pick([x, y], 2)), [Some(0), None, None, None, Some(1)]);
        }
        assert_eq!(pick([-40., -40.], 4), None);
        assert_eq!(pick([0., 50.], 1), Some(0));
        assert_eq!(pick([0., -47.], 1), None);
    }
}
