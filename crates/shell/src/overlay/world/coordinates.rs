use client::camera::Fit;
use model::{Frame, Places};

/// A trainer map without a fit has no conversion, not an identity conversion.
#[derive(Clone, Copy)]
pub(super) struct Coordinates<'a> {
    pub frame: &'a Frame,
    fit: Option<Fit>,
    pub ground: [f32; 3],
}

impl<'a> Coordinates<'a> {
    pub fn resolve(frame: &'a Frame, places: Places, fit: Option<Fit>) -> Option<Self> {
        let fit = match places {
            Places::Camera => None,
            Places::Trainer => Some(fit?),
        };
        let ground = frame.ground();
        let ground = fit.map_or_else(|| ground.map(|v| v as f32), |fit| fit.counts(ground));
        Some(Self { frame, fit, ground })
    }

    pub fn to_camera(self, at: [f64; 3]) -> [f32; 3] {
        self.fit.map_or_else(|| at.map(|v| v as f32), |fit| fit.to_camera(at))
    }

    pub fn to_map(self, at: [f32; 3]) -> [f64; 3] {
        self.fit.map_or_else(|| at.map(f64::from), |fit| fit.to_game(at))
    }

    pub fn direction(self, axis: [f32; 3]) -> [f64; 3] {
        self.fit.map_or_else(|| axis.map(f64::from), |fit| fit.way(axis))
    }

    pub fn span(self, metres: f32) -> f32 {
        metres / self.ground.into_iter().fold(0., f32::max)
    }
}

#[test]
fn only_camera_maps_work_without_a_fit() {
    let frame = Frame { metre: 100., ..Frame::straight([0, 2, 1], model::Point { x: 0., y: 0. }, (1., 1.)) };
    assert!(Coordinates::resolve(&frame, Places::Trainer, None).is_none());
    let coordinates = Coordinates::resolve(&frame, Places::Camera, None).unwrap();
    assert_eq!(coordinates.span(1.), 100.);
    assert_eq!(coordinates.ground, [0.01, 0., 0.01]);
    let at = [1., -2., 3.];
    assert_eq!(coordinates.to_map(coordinates.to_camera(at)), at);
}
