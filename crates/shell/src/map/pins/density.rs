use client::map::world::{MAX_PINS, Names, RADII, Settings};
use gpui_kit::{App, Div, prelude::*};
use tweak_ui::widgets::{Size, segmented};

use super::{Pins, metres, row, section, slider};
use crate::ui::{
    key,
    text::{digits, t},
};

type Density = (u16, u8, Names);
const PRESETS: [Density; 3] = [(50, 10, Names::Sights), (200, 30, Names::All), (400, 50, Names::All)];
const NAMES: [Names; 3] = [Names::Sights, Names::Near, Names::All];

fn apply(world: &mut Settings, at: usize) {
    (world.radius, world.max_pins, world.names) = PRESETS[at];
}

impl Pins {
    pub(super) fn density(&self, now: Settings, cx: &App) -> Div {
        let preset = PRESETS.iter().position(|&p| p == (now.radius, now.max_pins, now.names)).unwrap_or(PRESETS.len());
        let labels = [key::WORLD_FEW, key::WORLD_NORMAL, key::WORLD_EVERYTHING].map(|label| t(cx, label));
        let set = self.change(apply);
        let title = t(cx, key::WORLD_DENSITY);
        let presets = segmented("world-density", title, labels, preset, move |at, _, cx| set(at, cx));
        let radius = self.change(|world, radius| world.radius = radius);
        let shown = digits(cx, &now.max_pins.to_string()).into();
        let limit = self.change(|world, max| world.max_pins = max);
        let named = NAMES.iter().position(|&names| names == now.names).unwrap_or(0);
        let labels = [key::WORLD_NAMES_SIGHTS, key::WORLD_NAMES_NEAR, key::WORLD_NAMES_ALL].map(|label| t(cx, label));
        let set = self.change(|world, at: usize| world.names = NAMES[at]);
        let names = segmented("world-names", t(cx, key::WORLD_NAMES), labels, named, move |at, _, cx| set(at, cx));
        section(key::WORLD_DENSITY, presets.size(Size::Sm), cx)
            .child(slider(key::OVERLAY_WORLD_RADIUS, None, &RADII, now.radius, metres(now.radius, cx), radius, cx))
            .child(slider(key::OVERLAY_WORLD_MOST, None, &MAX_PINS, now.max_pins, shown, limit, cx))
            .child(row(key::WORLD_NAMES, Some(key::WORLD_NAMES_HELP), names.size(Size::Sm), cx))
            .child(self.switch(key::WORLD_BRIEF, None, now.brief, |world, on| world.brief = on, cx))
            .child(self.switch(
                key::OVERLAY_WORLD_HEIGHTLESS,
                Some(key::WORLD_LEVEL_HELP),
                now.heightless,
                |world, on| world.heightless = on,
                cx,
            ))
    }
}

#[test]
fn presets_change_only_density_and_normal_restores_the_defaults() {
    let custom = Settings { heightless: true, hold: true, ..Settings::default() };
    let mut now = custom;
    for at in [0, 2, 1] {
        apply(&mut now, at);
        assert!(RADII.contains(&now.radius) && MAX_PINS.contains(&now.max_pins));
        assert!(now.heightless && now.hold);
    }
    assert_eq!(now, custom);
}
