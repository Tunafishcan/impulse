//! The wheel round the pin aimed at: what may be done with it, each a part of the ring, and the one the mouse points at.

use gpui_kit::{
    Bounds, Context, Entity, IntoElement, PathBuilder, Pixels, Point, Render, Window, canvas, component::v_flex, div, point, prelude::*, px,
};
use tweak_ui::{
    Text, tokens,
    widgets::{icon, text},
};

use crate::{
    hotkeys::{caption, pin_action},
    overlay::{
        wheel_layout::{INNER, OUTER, SIDE, Sector, sectors},
        world::WorldPins,
    },
    ui::{assets::Icon, key, redraw_on, text::t},
};

const WORDS: f32 = (INNER + OUTER) / 2.;
const WIDE: f32 = 78.;
const TALL: f32 = 40.;

pub(in crate::overlay) struct WheelCard(Entity<WorldPins>);

impl WheelCard {
    pub fn new(world: Entity<WorldPins>, cx: &mut Context<Self>) -> Self {
        redraw_on(&[&world], cx);
        Self(world)
    }
}

fn at(center: Point<Pixels>, radius: f32, turn: f32) -> Point<Pixels> {
    let (sin, cos) = turn.sin_cos();
    center + point(px(sin * radius), px(-cos * radius))
}

fn ring(mut path: PathBuilder, bounds: Bounds<Pixels>, sector: Sector) -> PathBuilder {
    let (turn, whole) = (sector.center, sector.whole());
    let mut arc = |radius: f32, onward: f32| {
        let side = sector.half_at(radius);
        let from = at(bounds.center(), radius, turn - side * onward);
        if whole || onward > 0. {
            path.move_to(from)
        } else {
            path.line_to(from)
        }
        // In two: one arc cannot go all the way round.
        for turn in [turn, turn + side * onward] {
            path.arc_to(point(px(radius), px(radius)), px(0.), false, onward > 0., at(bounds.center(), radius, turn));
        }
        if whole || onward < 0. {
            path.close();
        }
    };
    arc(OUTER, 1.);
    arc(INNER, -1.);
    path
}

impl Render for WheelCard {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let place = div().relative().size(px(SIDE));
        let world = self.0.read(cx);
        let Some((wheel, hints)) = world.wheel().zip(world.hints()) else { return place };
        let tk = tokens(cx);
        let parts = sectors(hints.can.len()).zip(&hints.can).map(|(sector, &(global, does))| {
            let (label, glyph) = pin_action(global);
            let glyph = if does == key::WORLD_UNFOUND { Icon::Undo } else { glyph };
            let does = if does == caption(global) { label } else { does };
            let (fill, line, ink) = if wheel.pick == Some(global) {
                (tk.color.accent.base, tk.color.accent.base, tk.color.accent.fg)
            } else {
                (tk.color.scrim, tk.color.stroke_2, tk.color.text_1)
            };
            let shape = canvas(
                |_, _, _| {},
                move |bounds, _, window, _| {
                    for (path, color) in [(PathBuilder::fill(), fill), (PathBuilder::stroke(px(1.)), line)] {
                        if let Ok(path) = ring(path, bounds, sector).build() {
                            window.paint_path(path, color);
                        }
                    }
                },
            );
            let center = at(point(px(SIDE / 2.), px(SIDE / 2.)), WORDS, sector.center);
            let words = v_flex()
                .absolute()
                .left(center.x - px(WIDE / 2.))
                .top(center.y - px(TALL / 2.))
                .w(px(WIDE))
                .h(px(TALL))
                .items_center()
                .justify_center()
                .gap(tk.u(1.))
                .text_center()
                .child(icon(glyph.path(), 16., ink))
                .child(text(Text::Tag, t(cx, does), cx).text_color(ink));
            div().absolute().inset_0().child(shape.absolute().size_full()).child(words)
        });
        place.children(parts)
    }
}
