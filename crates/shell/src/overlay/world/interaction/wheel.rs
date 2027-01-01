use client::bindings::Global;
use overlay_window::place;

use super::Hints;
use crate::overlay::{
    InGame, Layer, Playing,
    in_game::WHEEL_LAYER,
    wheel_layout::{self, SIDE},
};

pub(in crate::overlay) struct Wheel {
    pub pick: Option<Global>,
    scale: f32,
}

impl Wheel {
    pub(super) fn open(layer: &Layer, in_game: &InGame, aim: Option<[u32; 2]>) -> Option<Self> {
        let Playing::Front(window) = layer.playing else { return None };
        let scale = place::monitor(window)?.scale;
        let layers = in_game.layers()?;
        layers.interact(WHEEL_LAYER, true);
        layers.block(true);
        // The hidden cursor may be stuck at an edge. The window and frame can differ in size.
        if let Some((width, height)) = in_game.scene().and_then(|scene| scene.frame())
            && let Some([x, y]) = aim
            && let Some(area) = place::area(window)
        {
            let middle = [x * area.width / width.max(1), y * area.height / height.max(1)];
            foreground::move_cursor(window, middle.map(|v| v as i32));
        }
        Some(Self { pick: None, scale })
    }

    pub(super) fn close(&self, layer: &Layer, in_game: &InGame) {
        if let Some(layers) = in_game.layers() {
            if !layer.is_inside() {
                layers.block(false);
            }
            layers.interact(WHEEL_LAYER, false);
        }
    }

    pub(super) fn turn(&mut self, point: [i16; 2], hints: &Hints) -> bool {
        let offset = point.map(|v| f32::from(v) / self.scale - SIDE / 2.);
        let pick = wheel_layout::pick(offset, hints.can.len()).map(|i| hints.can[i].0);
        std::mem::replace(&mut self.pick, pick) != pick
    }
}
