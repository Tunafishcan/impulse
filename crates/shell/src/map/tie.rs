//! The way to tie the open map to its game, beside the big map's buttons: the player's marker to take from there onto the
//! map, and a word on what comes next. The stage carries it.

use std::rc::Rc;

use client::map::own::OwnMaps;
use gpui_kit::{
    AnyElement, App, Context, Div, Entity, EventEmitter, FocusHandle, IntoElement, MouseButton, MouseDownEvent, Pixels, Render,
    Role as Aria, SharedString, Window, component::h_flex, div, prelude::*, px,
};
use i18n::{Arg, Key};
use model::{Point, Ref};
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Press, Side, Size, Variant, WithTip, button, control, icon, icon_button, progress_ring, text, tip},
};

use super::{
    BUTTON, Maps,
    board::Board,
    maps::{FAR, MapsEvent, TieStep},
    player::{PlayerMarker, glyph},
    screen::MapScreen,
};
use crate::ui::{
    assets::Icon,
    floating, key,
    text::{t, tf},
};

pub(super) const MARKER: f32 = 44.;
// So near the place just told, a slip is mended before the walk.
const JUST_TOLD: u32 = 10;

pub(super) enum TieEvent {
    /// The marker was pressed: it goes with the cursor.
    Lifted(gpui_kit::Point<Pixels>),
    /// What the stage shows of it may differ; the metres walked are not told.
    Marked,
}

impl EventEmitter<TieEvent> for Tie {}

pub(super) struct Tie {
    maps: Entity<Maps>,
    board: Entity<Board>,
    // `Board::asks_place` of the map shown.
    asks: bool,
    marks: Rc<[Point]>,
    loose: bool,
    // The map tied just now: the user looks where it has them and mends it, until DONE or another map.
    checked: Option<Ref>,
    // The map view's: a press here leaves it the map's keys.
    map: FocusHandle,
}

impl Tie {
    pub fn new(maps: Entity<Maps>, map: FocusHandle, cx: &mut Context<Self>) -> Self {
        let board = maps.read(cx).board().clone();
        cx.observe(&maps, |tie, _, cx| tie.refresh(cx)).detach();
        cx.observe(&board, |tie, _, cx| tie.refresh(cx)).detach();
        cx.subscribe(&maps, |tie, _, event: &MapsEvent, cx| match event {
            MapsEvent::Tied => tie.check(cx),
            MapsEvent::TieStep => cx.notify(),
            _ => {}
        })
        .detach();
        cx.observe_global::<PlayerMarker>(|_, cx| cx.notify()).detach();
        cx.observe_global::<MapScreen>(|_, cx| cx.notify()).detach();
        Self { maps, board, asks: false, marks: Rc::default(), loose: false, checked: None, map }
    }

    fn refresh(&mut self, cx: &mut Context<Self>) {
        let board = self.board.read(cx);
        self.asks = board.asks_place();
        self.checked.take_if(|map| board.id() != Some(map));
        let told = self.maps.read(cx).told(cx).filter(|_| self.asks || self.checks(cx)).unwrap_or_default();
        (self.marks, self.loose) = (told.places.into(), told.loose);
        cx.emit(TieEvent::Marked);
        cx.notify();
    }

    /// The marker stands beside the map's buttons.
    pub fn asks(&self) -> bool {
        self.asks
    }

    /// The places told, while they can be moved.
    pub fn marks(&self) -> Rc<[Point]> {
        self.marks.clone()
    }

    /// The player's marker on the map can be moved to where they stand.
    pub fn checks(&self, cx: &App) -> bool {
        self.checked.is_some() && self.board.read(cx).map.ready().is_some_and(|map| map.frame.is_some())
    }

    pub fn check(&mut self, cx: &mut Context<Self>) {
        self.checked = self.board.read(cx).id().cloned();
        self.refresh(cx);
    }

    pub fn done(&mut self, cx: &mut Context<Self>) {
        self.checked = None;
        self.refresh(cx);
    }

    pub fn mend(&self, from: Point, to: Point, cx: &mut Context<Self>) {
        self.maps.update(cx, |maps, cx| maps.move_told(from, to, cx));
    }

    fn marker(&self, step: TieStep, cx: &Context<Self>) -> AnyElement {
        let (tk, name) = (tokens(cx), t(cx, key::MAP_TIE));
        let share = match step {
            TieStep::Walk(metres) => metres as f32 / FAR as f32,
            TieStep::Again => 1.,
            _ => 0.,
        };
        let on = step.takes() || step == TieStep::Offer;
        let ink = if on { PlayerMarker::ink(cx) } else { tk.color.text_4 };
        let shape = icon(glyph(PlayerMarker::get(cx).shape).path(), 20., ink);
        let ring = progress_ring("map-tie-walked", t(cx, key::MAP_TIE_WALK), share, MARKER - 6., cx).child(shape);
        let face = floating(cx).id("map-tie").occlude().size(px(MARKER)).rounded_full().flex().items_center().justify_center().child(ring);
        let marker =
            control(face, Aria::Button, name.clone(), cx).tip(tip(words(step).map_or(name, |words| t(cx, words))).side(Side::Left));
        match step {
            TieStep::Offer => marker.cursor_pointer().on_press(cx.listener(|tie, _, window, cx| tie.begin(window, cx))).into_any_element(),
            step if step.takes() => {
                let lift = cx.listener(|tie, event: &MouseDownEvent, window, cx| {
                    window.focus(&tie.map, cx);
                    cx.emit(TieEvent::Lifted(event.position));
                });
                marker.cursor_grab().on_mouse_down(MouseButton::Left, lift).into_any_element()
            }
            _ => marker.into_any_element(),
        }
    }

    fn begin(&self, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.map, cx);
        self.maps.update(cx, |maps, cx| maps.tie(cx));
    }

    /// Until the user closes it once, for every map: the marker stays, with its tip.
    fn offer(&self, cx: &Context<Self>) -> Option<Div> {
        if MapScreen::get(cx).tie_known {
            return None;
        }
        let begin = button("map-tie-offer", t(cx, key::MAP_TIE), Variant::Ghost, Role::Neutral, Size::Sm, cx)
            .on_press(cx.listener(|tie, _, window, cx| tie.begin(window, cx)));
        let close = self.cross(key::CLOSE, cx, |_, cx| MapScreen::edit(|screen| screen.tie_known = true, cx));
        Some(chip(cx).pl(tokens(cx).u(1.)).child(begin).child(close))
    }

    fn cross(&self, name: Key, cx: &Context<Self>, press: fn(&mut Self, &mut Context<Self>)) -> impl IntoElement + use<> {
        let cross = icon(Icon::Close.path(), 11., tokens(cx).color.text_3);
        icon_button("map-tie-close", t(cx, name), cross, 26., cx).on_press(cx.listener(move |tie, _, window, cx| {
            window.focus(&tie.map, cx);
            press(tie, cx);
        }))
    }

    /// What comes next, and the way out.
    fn next(&self, step: TieStep, cx: &Context<Self>) -> Option<Div> {
        let words = match step {
            TieStep::Walk(metres) if metres < JUST_TOLD => key::MAP_TIE_TOLD,
            step => words(step)?,
        };
        let walked = match step {
            TieStep::Walk(metres) => Some(text(Text::Code, walked(metres, cx), cx).text_color(tokens(cx).color.text_1)),
            _ => None,
        };
        let cancel = self.cross(key::CANCEL, cx, |tie, cx| tie.maps.update(cx, |maps, cx| maps.untie(cx)));
        Some(says(words, cx).children(walked).child(cancel))
    }

    fn mends(&self, cx: &Context<Self>) -> Div {
        let words = if self.loose { key::MAP_TIE_LOOSE } else { key::MAP_TIE_CHECK };
        let done = button("map-tie-done", t(cx, key::DONE), Variant::Ghost, Role::Accent, Size::Sm, cx);
        says(words, cx).child(done.on_press(cx.listener(|tie, _, window, cx| {
            window.focus(&tie.map, cx);
            tie.done(cx);
        })))
    }
}

pub fn walked(metres: u32, cx: &App) -> SharedString {
    tf(cx, key::MAP_TIE_WALKED, &[("n", Arg::Num(metres.into())), ("far", Arg::Num(FAR.into()))])
}

fn words(step: TieStep) -> Option<Key> {
    match step {
        TieStep::Offer => None,
        TieStep::Start => Some(key::MAP_TIE_START),
        TieStep::Search => Some(key::MAP_TIE_LOOK),
        TieStep::First => Some(key::MAP_TIE_PUT),
        TieStep::Walk(_) => Some(key::MAP_TIE_WALK),
        TieStep::Again => Some(key::MAP_TIE_NEXT),
    }
}

fn chip(cx: &Context<Tie>) -> Div {
    let tk = tokens(cx);
    h_flex().gap(tk.u(2.)).pr(tk.u(1.)).min_h(px(BUTTON))
}

fn says(words: Key, cx: &Context<Tie>) -> Div {
    let tk = tokens(cx);
    chip(cx).pl(tk.u(3.)).child(text(Text::Hint, t(cx, words), cx).min_w_0().text_color(tk.color.text_1))
}

impl Render for Tie {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let board = self.board.read(cx);
        let own = board.awaits_camera() && board.id().is_some_and(OwnMaps::holds);
        let step = self.maps.read(cx).tie_step(cx);
        let chip = match step {
            Some(TieStep::Offer) => self.offer(cx),
            Some(step) => self.next(step, cx),
            None if self.checks(cx) => Some(self.mends(cx)),
            None => own.then(|| says(key::MAP_OWN_WAITS, cx).pr(tokens(cx).u(3.))),
        };
        // In the place of FOLLOW ME, or beside it.
        let marker = step.map(|step| self.marker(step, cx));
        let place = div().flex_none().w(px(BUTTON)).flex().justify_center().children(marker);
        let chip = chip.map(|chip| floating(cx).occlude().min_w_0().child(chip));
        h_flex().size_full().justify_end().gap(tokens(cx).u(3.)).children(chip).child(place)
    }
}
