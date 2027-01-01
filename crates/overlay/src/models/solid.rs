//! What a model is made of: a few solids, each with its motion. No mesh: numbers, as `body.wgsl` has them in `Numbers`.

use overlay_sdk::Shape;

pub const SOLIDS: usize = 4;

/// In its own units: 0 is the place it stands on, y goes up, z to the viewer. About one high: its ring and its glow are of that size.
#[derive(Clone, Copy, Debug, Default)]
pub struct Look {
    /// How high the light in it is, and how much of it comes out.
    pub core: f32,
    pub glow: f32,
    /// How high the beam goes that shows a target from afar.
    pub beam: f32,
    /// As those of a `Shape`.
    pub life: f32,
    pub least: f32,
    pub most: f32,
}

/// The default is none.
#[derive(Clone, Copy, Debug, Default)]
pub struct Solid {
    pub form: Form,
    pub motion: Motion,
}

/// Made of a `Round`, a `Spike` or an `Arrow`. The default is none.
#[derive(Clone, Copy, Debug, Default)]
pub struct Form {
    /// As the shader reads it.
    numbers: [[f32; 4]; 3],
    /// How far it comes from the axis, and how high.
    reach: [f32; 2],
}

/// Each pair is from and to, there and back within a beat.
#[derive(Clone, Copy, Debug)]
pub struct Motion {
    /// How far it turns to each side about y, in radians, and the seconds of it.
    pub swing: [f32; 2],
    /// Its seconds, and how much of the first one is over.
    pub beat: [f32; 2],
    /// Of the form's middle.
    pub height: [f32; 2],
    pub size: [f32; 2],
    pub light: [f32; 2],
    /// Over 1 it stays at `from` for longer.
    pub sharp: f32,
    /// 1: `height` and `size` go one way and start over, and `light`, there and back, is how much of it shows.
    pub anew: f32,
}

/// A coin, a puck or a ring: round about z, or about y when it lies.
#[derive(Clone, Copy, Debug, Default)]
pub struct Round {
    pub lies: bool,
    pub radius: f32,
    /// Of its thickness.
    pub half: f32,
    /// Of its edges.
    pub cut: f32,
    /// Through a ring, which is lit all over.
    pub hole: f32,
    /// In both faces: its radius and how deep it is.
    pub dish: [f32; 2],
    /// Of a face, from and to: it is lit.
    pub band: [f32; 2],
    /// Half its side, in the middle of both faces; not for one that lies.
    pub icon: f32,
}

/// It stands on its tip, with lit edges.
#[derive(Clone, Copy, Debug, Default)]
pub struct Spike {
    /// Of its top, across and deep.
    pub half: [f32; 2],
    pub tall: f32,
}

/// It points down, with lit faces.
#[derive(Clone, Copy, Debug, Default)]
pub struct Arrow {
    pub half: f32,
    /// How much higher its ends are than its tip.
    pub rise: f32,
    pub thick: f32,
    /// Half of it.
    pub deep: f32,
    /// Of its edges.
    pub cut: f32,
}

impl Default for Motion {
    fn default() -> Self {
        Self { swing: [0., 1.], beat: [1., 0.], height: [0.; 2], size: [1.; 2], light: [1.; 2], sharp: 1., anew: 0. }
    }
}

impl From<Round> for Form {
    fn from(Round { lies, radius, half, cut, hole, dish, band, icon }: Round) -> Self {
        let numbers = [[1., f32::from(u8::from(lies)), radius, half], [cut, hole, dish[0], dish[1]], [band[0], band[1], 0., icon]];
        Self { numbers, reach: if lies { [radius, half] } else { [radius.hypot(half), radius] } }
    }
}

impl From<Spike> for Form {
    fn from(Spike { half, tall }: Spike) -> Self {
        Self { numbers: [[2., tall, half[0], half[1]], [0.; 4], [0.; 4]], reach: [half[0].hypot(half[1]), tall] }
    }
}

impl From<Arrow> for Form {
    fn from(Arrow { half, rise, thick, deep, cut }: Arrow) -> Self {
        Self { numbers: [[3., 0., half, rise], [thick, deep, cut, 0.], [0.; 4]], reach: [half.hypot(deep), rise + thick] }
    }
}

impl Solid {
    fn reach(&self) -> [f32; 2] {
        let [aside, up] = self.form.reach;
        let [size, height] = [self.motion.size, self.motion.height].map(|[from, to]| from.max(to));
        [aside * size, height + up * size]
    }

    fn numbers(self) -> impl Iterator<Item = f32> {
        let Motion { swing, beat, height, size, light, sharp, anew } = self.motion;
        self.form.numbers.into_iter().flatten().chain([swing, beat, height, size, light, [sharp, anew]].into_iter().flatten())
    }
}

/// Then how far the box round them comes from the axis, however they move.
pub fn shape(solids: [Solid; SOLIDS], look: Look) -> (Shape, f32) {
    let Look { core, glow, beam, life, least, most } = look;
    let reach = |i: usize| solids.iter().map(|solid| solid.reach()[i]).fold(0., f32::max);
    let (half, top) = (reach(0), reach(1));
    let all = solids.into_iter().flat_map(Solid::numbers);
    let mut shape = Shape { top, middle: core, life, least, most, ..Shape::default() };
    shape.numbers.iter_mut().zip(all.chain([half, top, core, glow, beam])).for_each(|(place, number)| *place = number);
    (shape, half)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_numbers_lie_as_the_shader_has_them() {
        let coin = Round { radius: 0.4, half: 0.3, icon: 4., ..Round::default() };
        let coin = Solid { form: coin.into(), motion: Motion { height: [5., 6.], ..Motion::default() } };
        let (shape, half) =
            shape([Solid::default(), coin, Solid::default(), Solid::default()], Look { core: 7., glow: 8., beam: 9., ..Look::default() });
        assert_eq!(
            shape.numbers[24..48],
            [1., 0., 0.4, 0.3, 0., 0., 0., 0., 0., 0., 0., 4., 0., 1., 1., 0., 5., 6., 1., 1., 1., 1., 1., 0.]
        );
        assert_eq!(shape.numbers[96..102], [0.5, 6.4, 7., 8., 9., 0.]);
        assert_eq!([shape.middle, shape.top, half], [7., 6.4, 0.5]);
    }

    #[test]
    fn its_box_holds_every_solid_wherever_it_moves() {
        let boxed = |form, motion| {
            let (shape, half) = shape([Solid { form, motion }; SOLIDS], Look::default());
            [half, shape.top]
        };
        let lies = Round { lies: true, radius: 2., half: 0.5, ..Round::default() };
        let grows = Motion { height: [1., 0.], size: [1., 2.], ..Motion::default() };
        assert_eq!(boxed(lies.into(), grows), [4., 2.]);
        assert_eq!(boxed(Spike { half: [0.3, 0.4], tall: 2. }.into(), Motion::default()), [0.5, 2.]);
        let arrow = Arrow { half: 0.3, rise: 1., thick: 0.5, deep: 0.4, cut: 0. };
        assert_eq!(boxed(arrow.into(), Motion::default()), [0.5, 1.5]);
    }
}
