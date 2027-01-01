//! Tracking a pin: the one pin the player goes to, drawn on both boards as a line and read in a strip. It follows the
//! live run: a pin found moves it to the next unfound one of its group, and the run's end stops it.

use client::map::{Place, state::Link};
use gpui_kit::{Context, Entity};
use model::Ref;

use super::{
    super::board::{Board, Spot},
    Maps,
};

/// What is tracked, and its group by id, which outlives the pin: a pin found or deleted still says where to go next.
pub(super) struct Tracked {
    spot: Spot,
    group: Option<Link>,
}

impl Tracked {
    pub(super) fn at(board: &Board, place: &Place) -> Option<Self> {
        let at = board.locate(place)?.at;
        let spot = Spot { map: board.id()?.clone(), pin: place.pinned(board.map.ready()?), at };
        Some(Self { spot, group: None })
    }

    fn index(&self, board: &Board) -> Option<usize> {
        self.spot.pin.index_near(board.map.ready()?, self.spot.at)
    }
}

impl Maps {
    pub fn tracking(&self) -> Option<&Spot> {
        self.tracked.as_ref().map(|tracked| &tracked.spot)
    }

    /// While the game runs.
    pub(super) fn track(&mut self, tracked: Tracked, cx: &mut Context<Self>) {
        if self.runs.read(cx).live_run().is_none() {
            return;
        }
        self.tracked = Some(tracked);
        self.reconcile(cx);
    }

    pub fn stop_tracking(&mut self, cx: &mut Context<Self>) {
        if self.tracked.take().is_some() {
            self.project(cx);
            cx.notify();
        }
    }

    /// NEXT UNFOUND: the one after the tracked pin among its group's by distance; with none tracked, the nearest on show
    /// on the live map.
    pub fn track_next(&mut self, cx: &mut Context<Self>) {
        let board = match &self.tracked {
            Some(tracked) => self.holder(&tracked.spot.map, cx),
            None => Some(self.live_map.read(cx).board.clone()),
        };
        let Some(board) = board else { return };
        let board = board.read(cx);
        let Some(player) = self.player(board, cx) else { return };
        let group = self.tracked.as_ref().and_then(|tracked| tracked.group.as_ref());
        let current = board.routed_enabled().map(|pin| pin.place);
        if let Some(next) = board.next_unfound(player, group, current.as_ref())
            && let Some(tracked) = Tracked::at(board, &next)
        {
            self.track(tracked, cx);
        }
    }

    /// The tracked pin may have been found, moved or deleted, or its map may have come in: read it again, and take the
    /// next one when it is found, its copy when it is hidden, or stop when it is gone or the run ended.
    pub(super) fn reconcile(&mut self, cx: &mut Context<Self>) {
        let Some(tracked) = &self.tracked else { return };
        let spot = &tracked.spot;
        if self.runs.read(cx).live_run().is_none() {
            return self.stop_tracking(cx);
        }
        // No board holding the map yet is no word on the pin.
        let Some(board) = self.holder(&spot.map, cx) else { return self.project(cx) };
        let board = board.read(cx);
        let here = board.locate_at(&spot.pin, tracked.index(board)).and_then(|pin| board.followed(&pin.place));
        let Some(here) = here.and_then(|place| board.locate(&place)) else { return self.stop_tracking(cx) };
        let link = here.group_id(&board.saved, &board.layers);
        let mut next = Some(here.place.clone());
        // With no fix there is no order to take the next by.
        if here.found
            && let Some(player) = self.player(board, cx)
        {
            next = board.next_unfound(player, link.as_ref(), Some(&here.place));
        }
        let Some(tracked) = next.and_then(|place| Tracked::at(board, &place)) else { return self.stop_tracking(cx) };
        self.tracked = Some(Tracked { group: link, ..tracked });
        self.project(cx);
        cx.notify();
    }

    /// The boards draw what is tracked.
    fn project(&self, cx: &mut Context<Self>) {
        let spot = self.tracking().cloned();
        let map = spot.as_ref().map(|spot| spot.map.clone());
        self.live_map.update(cx, |live, cx| {
            live.prefer(map, cx);
            cx.notify();
        });
        for board in [self.board.clone(), self.live_map.read(cx).board.clone()] {
            board.update(cx, |board, cx| {
                let index = self.tracked.as_ref().and_then(|tracked| tracked.index(board));
                board.set_route(spot.clone(), index, cx);
            });
        }
    }

    /// Prefer the writer, but the same map on another game's page may have a different frame.
    fn holder(&self, map: &Ref, cx: &gpui_kit::App) -> Option<Entity<Board>> {
        let game = self.runs.read(cx).live_game()?;
        [&self.board, &self.live_map.read(cx).board]
            .into_iter()
            .find(|board| {
                let board = board.read(cx);
                board.game() == Some(game) && board.ready_for(map)
            })
            .cloned()
    }

    /// Where the player is now on `board`'s map, while a board or the pins in the game go by it.
    fn player(&self, board: &Board, cx: &gpui_kit::App) -> Option<[f64; 3]> {
        let (game, run) = self.runs.read(cx).live_run()?;
        let map = board.map.ready().filter(|_| board.game() == Some(game))?;
        let tracker = run.tracker(map)?.read(cx);
        tracker.on(map.frame.as_ref()?).filter(|_| tracker.wanted()).map(|fix| fix.position)
    }
}
