//! Autofind: the pins the player comes up to in the game are found. The live board tells where the player is, the big one
//! writes.

use std::time::Instant;

use client::map::autofind::{Near, STAY, Settings, Visits, around};
use gpui_kit::{App, Context, Task};

use super::{
    super::{board::Then, screen::MapScreen},
    Maps,
};

impl Maps {
    pub(super) fn autofinds(cx: &App) -> bool {
        MapScreen::get(cx).autofind.on
    }

    pub(super) fn autofind_changed(&mut self, cx: &mut Context<Self>) {
        self.follow_minimap(false, cx);
        self.autofind(cx);
    }

    /// The player moved, or stands still by a pin that takes a stay.
    pub(super) fn autofind(&mut self, cx: &mut Context<Self>) {
        let live = self.live_map.read(cx).board.read(cx);
        let (Some(near), Some(map), Some(id)) = (self.unfound_around(cx), live.map.ready().cloned(), live.id().cloned()) else { return };
        let found = self.visits.come(&map, &near, MapScreen::get(cx).autofind.within, Instant::now());
        self._stay = if self.visits.waits() { Self::after_stay(cx) } else { Task::ready(()) };
        if found.is_empty() {
            return;
        }
        let ready = |maps: &Self, cx: &App| maps.board.read(cx).ready_for(&id);
        // The map a phone shows stays.
        let taken = self.watched && !ready(self, cx);
        if taken || !self.hold(&id, false, cx) || !ready(self, cx) {
            // They are found with a later move, once the board can keep it.
            return self.visits = Visits::default();
        }
        self.board.update(cx, |board, cx| board.then(&id, Then::Mark(found, true), cx));
    }

    fn after_stay(cx: &mut Context<Self>) -> Task<()> {
        cx.spawn(async |maps, cx| {
            cx.background_executor().timer(STAY).await;
            let _ = maps.update(cx, |maps, cx| maps.autofind(cx));
        })
    }

    /// A pin the user marks unfound where they stand stays so.
    pub(super) fn autofind_skips(&mut self, cx: &App) {
        if let (Some(near), Some(map)) = (self.unfound_around(cx), self.live_map.read(cx).board.read(cx).map.ready()) {
            self.visits.skip(map, &near, MapScreen::get(cx).autofind.within);
        }
    }

    fn unfound_around(&self, cx: &App) -> Option<Vec<Near>> {
        let Settings { within, .. } = Some(MapScreen::get(cx).autofind).filter(|autofind| autofind.on)?;
        let live = self.live_map.read(cx).board.read(cx);
        let (map, fix) = (live.map.ready()?, live.fix()?);
        let unfound = live.listing(map);
        let unfound = unfound.unfound();
        let mut near = around(map, &live.saved, fix.position, fix.height, within);
        near.retain(|near| unfound(&near.place));
        Some(near)
    }
}
