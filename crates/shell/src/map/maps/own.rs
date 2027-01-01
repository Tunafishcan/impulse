//! The user's own maps: made and named, begun where the game's camera is first found, deleted with all that is on them. They
//! go to their other PCs with the maps tied by hand, and come from them.

use std::rc::Rc;

use anyhow::Result;
use client::{library::GameId, map::own::OwnMaps};
use gpui_kit::{App, Context, Entity, SharedString, Task};
use i18n::Arg;
use model::{Camera, Map, Ref};

use super::{Board, Maps, MapsEvent};
use crate::ui::{key, text::tf};

impl Maps {
    pub(in crate::map) fn game(&self) -> Option<&GameId> {
        self.game.as_ref()
    }

    /// What the open game's next one is called unless the user says otherwise.
    pub(in crate::map) fn next_name(&self, cx: &App) -> SharedString {
        let number = self.game.as_ref().map_or(0, |game| self.own.of(game).len()) + 1;
        tf(cx, key::MAP_OWN_NAME, &[("number", Arg::Num(number as f64))])
    }

    /// One more for the open game; it opens.
    pub(in crate::map) fn create_own(&mut self, name: &str, cx: &mut Context<Self>) {
        let Some(game) = self.game.clone() else { return };
        let id = self.own.create(&game, name);
        self.own_edited(cx);
        if let Some(index) = self.offer_index(&id) {
            self.pick(index, cx);
        }
    }

    /// The open map is one of them.
    pub(in crate::map) fn chosen_own(&self) -> bool {
        self.offers.get(self.chosen).is_some_and(|offer| OwnMaps::holds(&offer.id))
    }

    pub(in crate::map) fn rename_own(&mut self, map: &Ref, name: &str, cx: &mut Context<Self>) {
        if self.own.rename(map, name) {
            self.own_edited(cx);
        }
    }

    pub(super) fn begin_own(&mut self, map: &Ref, camera: &Camera, cx: &mut Context<Self>) {
        if self.own.begin(map, camera) {
            // A closed board takes no fresher copy: it loads one as it opens.
            if !self.data_wanted(cx) && self.board.read(cx).id() == Some(map) {
                self.board.update(cx, |board, _| board.forget());
            }
            self.own_edited(cx);
        }
    }

    pub(super) fn move_own(&mut self, cx: &mut Context<Self>) -> bool {
        let library = self.library.read(cx);
        let changed = self.own.set_picks(library.local_game_ids());
        let moved = library.scanned().is_some_and(|list| self.own.moved(|game| list.moved_to(game).cloned()));
        if moved {
            cx.emit(MapsEvent::Edited);
        }
        if moved || changed {
            self.recalibrate(cx);
        }
        moved || changed
    }

    pub(in crate::map) fn delete_own(&mut self, map: &Ref, cx: &mut Context<Self>) {
        if self.own.delete(map) {
            self.let_go(map, cx);
            self.own_edited(cx);
            self.erase(map.clone(), cx).detach();
        }
    }

    /// Merges the user's other PCs' `documents` and answers with this PC's.
    pub fn merge_own(&mut self, documents: &[Vec<u8>], cx: &mut Context<Self>) -> Result<Vec<u8>> {
        if self.own.merge(documents)? {
            let shown = self.boards(cx).map(|board| board.read(cx).id().cloned());
            for map in shown.into_iter().flatten() {
                if self.own.deleted(&map) {
                    self.let_go(&map, cx);
                }
            }
            self.retie(cx);
        }
        Ok(self.own.document())
    }

    fn boards(&self, cx: &App) -> [Entity<Board>; 2] {
        [self.board.clone(), self.live_map.read(cx).board.clone()]
    }

    /// Both boards, before its data goes.
    fn let_go(&mut self, map: &Ref, cx: &mut Context<Self>) {
        if self.tracking().is_some_and(|spot| spot.map == *map) {
            self.stop_tracking(cx);
        }
        if self.board.read(cx).id() == Some(map) {
            self._load = Task::ready(());
        }
        let nearby = self.live_map.read(cx).nearby().clone();
        if nearby.read(cx).toast().is_some_and(|toast| toast.spot.map == *map) {
            nearby.update(cx, |nearby, cx| nearby.dismiss(cx));
        }
        for board in self.boards(cx) {
            if board.read(cx).id() == Some(map) {
                board.update(cx, |board, _| board.forget());
            }
        }
    }

    pub(super) fn retie(&mut self, cx: &mut Context<Self>) {
        self.recalibrate(cx);
        self.refresh_offers(true, cx);
        cx.notify();
    }

    fn recalibrate(&mut self, cx: &mut Context<Self>) {
        // The copy both boards hold is recalibrated once; the other board takes the result.
        let mut retied: Option<(Rc<Map>, Entity<Board>)> = None;
        for board in self.boards(cx) {
            if let Some((old, from)) = &retied
                && board.read(cx).map.ready().is_some_and(|copy| Rc::ptr_eq(old, copy))
                && super::super::live::share(from, &board, cx)
            {
                continue;
            }
            let shown = board.read(cx);
            let (Some(map), Some(game), Some(copy)) = (shown.id(), shown.game(), shown.map.ready()) else { continue };
            if let Some(change) = self.own.calibration(game, map, copy) {
                let old = copy.clone();
                board.update(cx, |board, cx| board.retie(change, cx));
                retied = Some((old, board));
            }
        }
    }

    fn own_edited(&mut self, cx: &mut Context<Self>) {
        cx.emit(MapsEvent::Edited);
        self.refresh_offers(false, cx);
    }
}
