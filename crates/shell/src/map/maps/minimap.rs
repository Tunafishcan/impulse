//! The live map's side of `Maps`: whether anything shows it, the live run it follows, the minimap's zoom.

use client::library::GameId;
use gpui_kit::{App, Context};

use super::{LiveRun, Maps, offers::Listing, put_first};

impl Maps {
    /// The live map follows the live run while the minimap, the nearby toast or the tracking strip is wanted, its pins
    /// stand in the game (`set_standing`), or pins are found by coming up to them.
    pub fn set_wanted(&mut self, minimap: bool, nearby: bool, tracking: bool, cx: &mut Context<Self>) {
        self.docked = minimap || nearby || tracking;
        self.live_map.update(cx, |live, cx| live.set_nearby(nearby, cx));
        self.follow_minimap(false, cx);
    }

    /// `game` has maps that may place its player: its record's, or those the user made or tied to it.
    pub fn minimapped(&self, game: &GameId, cx: &App) -> bool {
        !self.native(game, cx).is_empty() || self.own.has_live_map(game, &self.registry)
    }

    /// Whether its pins stand in the game's own world.
    pub fn set_standing(&mut self, on: bool, cx: &mut Context<Self>) {
        if self.standing != on {
            self.standing = on;
            self.follow_minimap(false, cx);
        }
    }

    /// The minimap's zoom: closer for more `levels`, further for fewer. With no live map there is nothing to zoom.
    pub fn zoom_minimap(&self, levels: f64, cx: &mut Context<Self>) {
        if self.live_map.read(cx).ready(cx) {
            self.live_map.update(cx, |live, cx| live.zoom_by(levels, cx));
        }
    }

    /// Placement and locale changes can invalidate a map without changing the offers.
    pub(super) fn follow_minimap(&mut self, reselect: bool, cx: &mut Context<Self>) {
        let live = self.runs.read(cx).live_run().filter(|_| self.docked || self.standing || Self::autofinds(cx));
        let run = live.and_then(|(game, run)| {
            let mut offers = self.offers_for(game, Listing::Live { located: run.location_tracker().is_some() }, cx);
            put_first(&mut offers, self.trainers.read(cx).game_profile(game).map().as_ref());
            (!offers.is_empty()).then(|| LiveRun { game: game.clone(), offers, run })
        });
        self.live_map.update(cx, |live, cx| {
            live.set_finds(Self::autofinds(cx), cx);
            live.set_run(run, reselect, cx);
        });
    }
}
