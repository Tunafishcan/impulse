//! `pnpm demo-theme`: the panel demo's themes, tweak-theme's presets as the app sends them. No test holds them to the kit:
//! a change there would fail the build here.

use std::{collections::BTreeMap, fs, path::Path};

use serde_json::json;
use tweak_theme::{BASE, css, extending, read, resolve};

fn main() {
    let mut themes = BTreeMap::new();
    for (name, preset) in [("default", BASE), ("web", "web")] {
        for (suffix, mode) in [("", "dark"), ("-light", "light")] {
            let mut file = extending(preset);
            file.insert("mode".into(), json!(mode));
            let (knobs, overrides) = read(&[&file]);
            themes.insert(format!("{name}{suffix}"), css(&resolve(&knobs, &overrides, None)));
        }
    }
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web/panel/demo/themes.json");
    fs::write(path, serde_json::to_vec(&themes).unwrap()).unwrap();
}
