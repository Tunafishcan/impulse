//! Where the user says they stand, on the map: the places told by their numbers, and the player's marker or one of those on
//! its way to another place, a glass over it.

use gpui_kit::{
    App, Bounds, ContentMask, Context, CursorStyle, Hitbox, MouseButton, Pixels, Window, fill, point, px, quad, rgb, size,
    transparent_black,
};
use model::{Map, Point, Tiles};

use super::{
    PaintLook, Stage,
    camera::{Camera, Pixel},
    input::{Drag, Grip},
    paint::{self, disc, place},
};
use crate::map::player::glyph;

const NUMBER: f32 = 24.;
// The glass over the marker, how far off it, and how much closer it shows the place.
const GLASS: f32 = 140.;
const AWAY: f32 = 36.;
const CLOSER: f64 = 2.5;
const CROSS: f32 = 8.;
// What is on its way, where it was.
const LEFT: f32 = 0.35;

/// What the user moves to say where they stand.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Taken {
    Player,
    /// The place told at this point.
    Place(Point),
}

impl Stage {
    /// The marker beside the buttons goes with the cursor; pressed again on its way, it goes back.
    pub(super) fn lift(&mut self, cursor: gpui_kit::Point<Pixels>, cx: &mut Context<Self>) {
        let grip = Grip::Told(Taken::Player);
        self.drag = self.taken().is_none().then_some(Drag { button: MouseButton::Left, last: cursor, moved: false, grip });
        cx.notify();
    }

    pub(super) fn taken(&self) -> Option<Taken> {
        match self.drag.as_ref()?.grip {
            Grip::Told(taken) => Some(taken),
            _ => None,
        }
    }

    /// What is on its way goes back once it can't be put: after DONE, with the game gone.
    pub(super) fn keep_told(&mut self, cx: &mut Context<Self>) {
        let kept = match self.taken() {
            Some(Taken::Player) => self.board.read(cx).ties(cx).is_some(),
            Some(Taken::Place(at)) => self.tie.as_ref().is_some_and(|tie| tie.read(cx).marks().contains(&at)),
            None => true,
        };
        if !kept {
            self.drag = None;
        }
        cx.notify();
    }

    /// What a press at `pixel` takes: the player, over the places.
    pub(super) fn hit_told(&self, camera: &Camera, pixel: Pixel, cx: &App) -> Option<Taken> {
        let tie = self.tie.as_ref()?.read(cx);
        let near = |at: Point, reach: f32| {
            let (x, y) = camera.to_view(at, self.size());
            (x - pixel.0).hypot(y - pixel.1) <= f64::from(reach / 2.)
        };
        let checks = tie.checks(cx) && self.board.read(cx).ties(cx).is_some();
        if self.player.is_some_and(|player| checks && near(player.at, paint::PLAYER)) {
            return Some(Taken::Player);
        }
        tie.marks().iter().rev().find(|at| near(**at, NUMBER)).map(|at| Taken::Place(*at))
    }

    pub(super) fn put(&mut self, taken: Taken, at: Point, cx: &mut Context<Self>) {
        match taken {
            Taken::Player => self.board.update(cx, |board, cx| board.stand(at, cx)),
            Taken::Place(from) => {
                if let Some(tie) = &self.tie {
                    tie.update(cx, |tie, cx| tie.mend(from, at, cx));
                }
            }
        }
    }

    pub(super) fn point_told(&self, hitbox: &Hitbox, window: &mut Window) {
        if self.taken().is_some() {
            window.set_cursor_style(CursorStyle::ClosedHand, hitbox);
        } else if self.shown.hovers_told {
            window.set_cursor_style(CursorStyle::OpenHand, hitbox);
        }
    }

    pub(super) fn paint_told(
        &mut self,
        map: &Map,
        pyramid: &Tiles,
        camera: &Camera,
        look: &PaintLook,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(marks) = self.tie.as_ref().map(|tie| tie.read(cx).marks()) else { return };
        let (origin, area, taken) = (self.bounds.origin, self.size(), self.taken());
        for (number, at) in marks.iter().enumerate() {
            let ink = if taken == Some(Taken::Place(*at)) { LEFT } else { 1. };
            self.paint_number(number + 1, place(origin, camera.to_view(*at, area)), ink, look, window, cx);
        }
        self.paint_player(camera, if taken == Some(Taken::Player) { LEFT } else { 1. }, look, window, cx);
        let Some(Drag { moved: true, grip: Grip::Told(taken), last: cursor, .. }) = self.drag else { return };
        self.paint_glass(map, pyramid, camera, cursor, look, window);
        match taken {
            Taken::Player => {
                let side = paint::PLAYER * look.player.0.size.scale();
                let turn = paint::turned_about(cursor, window.scale_factor(), 0.);
                let _ = window.paint_svg(disc(cursor, side), glyph(look.player.0.shape).path().into(), None, turn, look.player.1, cx);
            }
            Taken::Place(from) => {
                let number = marks.iter().position(|at| *at == from).map_or(1, |index| index + 1);
                self.paint_number(number, cursor, 1., look, window, cx);
            }
        }
    }

    fn paint_number(
        &mut self,
        number: usize,
        center: gpui_kit::Point<Pixels>,
        ink: f32,
        look: &PaintLook,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let edge = look.accent.opacity(ink);
        window.paint_quad(quad(disc(center, NUMBER), px(NUMBER / 2.), look.shadow.opacity(ink), px(2.), edge, Default::default()));
        let words = self.shown.counts.entry(number).or_insert_with(|| number.to_string().into()).clone();
        paint::number(words, center, edge, look, window, cx);
    }

    /// The map under the cursor, closer, over the marker or under it at the view's top.
    fn paint_glass(
        &mut self,
        map: &Map,
        pyramid: &Tiles,
        camera: &Camera,
        cursor: gpui_kit::Point<Pixels>,
        look: &PaintLook,
        window: &mut Window,
    ) {
        let off = px(AWAY + GLASS / 2.);
        let over = cursor.y - off - px(GLASS / 2.) >= self.bounds.top();
        let middle = point(cursor.x, if over { cursor.y - off } else { cursor.y + off });
        let glass = disc(middle, GLASS);
        let mut closer = *camera;
        (closer.center, closer.span) = (camera.to_plane(self.pixel(cursor), self.size()), camera.span * CLOSER);
        window.paint_quad(fill(glass, rgb(map.background)));
        window.with_content_mask(Some(ContentMask { bounds: glass }), |window| self.draw_tiles(pyramid, &closer, glass, window));
        for arm in [size(px(CROSS * 2.), px(1.)), size(px(1.), px(CROSS * 2.))] {
            window.paint_quad(fill(Bounds::centered_at(middle, arm), look.accent));
        }
        window.paint_quad(quad(glass, px(0.), transparent_black(), px(2.), look.accent, Default::default()));
    }
}
