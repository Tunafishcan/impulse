//! The game's world, open in the canvas or in a window over the game.

use client::{library::GameId, profile::OverlayMode};
use futures::stream::BoxStream;
use gpui_kit::App;
use model::{Failure, FailureKind, Scene, Sight, World};

use super::InGame;
use crate::map::Works;

impl InGame {
    /// Whether the live game's world may be opened: inside it, else over it once nothing is on its way inside.
    pub(in crate::overlay) fn opens_world(&self, cx: &App) -> bool {
        self.size().is_some() || !client::wine() && !self.off() && !self.coming() && self.runs.read(cx).process().is_some()
    }

    /// Looks for the game's camera, in the place of the world before.
    pub(in crate::overlay) fn open_world(&mut self, known: &[String], now: bool, cx: &App) -> Result<BoxStream<'static, Sight>, Failure> {
        let inside = self.layers.as_ref().filter(|_| self.size().is_some());
        let World { scene, sights } = match (inside, self.runs.read(cx).process()) {
            (Some(layers), _) => layers.world(known, now)?,
            (None, Some(game)) => self.dll.read(cx).files().over(game, known, now)?,
            (None, None) => return Err(Failure::new(FailureKind::GameExited)),
        };
        self.scene_over = inside.is_none();
        scene.hide_from_capture(self.settings.read(cx).prefs().hide_from_capture);
        self.scene = Some(scene);
        Ok(sights)
    }

    /// The world is open over the game.
    pub(in crate::overlay) fn world_over(&self) -> bool {
        self.scene.is_some() && self.scene_over
    }

    pub(in crate::overlay) fn close_world(&mut self) {
        self.scene = None;
    }

    pub(in crate::overlay) fn scene(&self) -> Option<&dyn Scene> {
        self.scene.as_deref()
    }

    /// What of the pins' settings works in `game`: as it runs, else by its mode.
    pub(in crate::overlay) fn works(&self, game: Option<&GameId>, cx: &App) -> Works {
        let live = game.is_some() && self.runs.read(cx).live_game() == game;
        let inside = match live {
            true => self.coming() || self.size().is_some() && !self.world_over(),
            false => self.mode_of(game, cx) == OverlayMode::InGame,
        };
        // Its first frame tells.
        let scene = self.scene().filter(|scene| live && scene.frame().is_some());
        Works { inside, bodies: inside && scene.is_none_or(|scene| scene.bodies()) }
    }
}
