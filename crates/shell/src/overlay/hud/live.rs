//! The HUD's side of the live map: what the docks tell it and what it lets go of.

use gpui_kit::{App, Context, Window};

use super::Hud;
use crate::overlay::layout::{MINIMAP_DOCK, MODS_DOCK, NEARBY_DOCK, TRACKING_DOCK};

impl Hud {
    /// The toast's choices are prefs; its entity is the map's.
    pub(super) fn tell_nearby(&self, cx: &mut Context<Self>) {
        let choices = self.settings.read(cx).prefs().nearby;
        let nearby = self.maps.read(cx).live_map().read(cx).nearby().clone();
        nearby.update(cx, |nearby, cx| nearby.set_settings(choices, cx));
    }

    /// The cheat list is the page's too: docked only while the HUD is up.
    pub(super) fn tell_mods(&self, cx: &mut Context<Self>) {
        self.cheat_list.update(cx, |list, cx| list.set_docked(self.over, cx));
    }

    /// The live map follows the live run while the minimap's, the Nearby or the TRACKING dock is shown.
    pub(super) fn dock_minimap(&self, cx: &mut Context<Self>) {
        let docks = self.docks.read(cx);
        let (minimap, nearby, tracking) = (docks.is_shown(&MINIMAP_DOCK), docks.is_shown(&NEARBY_DOCK), docks.is_shown(&TRACKING_DOCK));
        self.maps.update(cx, |maps, cx| maps.set_wanted(minimap, nearby, tracking, cx));
    }

    /// Only a live game with a map has a minimap to toggle.
    pub(super) fn minimap_key(&mut self, cx: &mut Context<Self>) {
        if self.runs.read(cx).live_game().is_some_and(|live| self.maps.read(cx).minimapped(live, cx)) {
            self.docks.update(cx, |docks, cx| docks.toggle(&MINIMAP_DOCK, cx));
        }
    }

    pub(super) fn minimapped(&self, cx: &App) -> bool {
        self.library.read(cx).open_id().is_some_and(|game| self.maps.read(cx).minimapped(game, cx))
    }

    /// The dock's minimap lets go of its tiles, its toast of its picture, once not drawn: out of the overlay, the dock
    /// closed, a game without maps of its own, or (the minimap) no live map.
    pub(super) fn let_go(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let docks = self.docks.read(cx);
        let (minimap, nearby) = (docks.is_shown(&MINIMAP_DOCK), docks.is_shown(&NEARBY_DOCK));
        let hide_mods = self.over && !docks.is_shown(&MODS_DOCK);
        let drawn = self.over && self.minimapped(cx);
        if hide_mods {
            self.cheat_list.update(cx, |list, cx| list.hide_dock(cx));
        }
        if !(drawn && minimap && self.maps.read(cx).live_map().read(cx).ready(cx)) {
            self.minimap.update(cx, |minimap, cx| minimap.hide(window, cx));
        }
        if !(drawn && nearby) {
            self.nearby.update(cx, |toast, cx| toast.hide(window, cx));
        }
    }
}
