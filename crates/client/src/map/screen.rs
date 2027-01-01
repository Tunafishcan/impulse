//! `map.json`: how the map's screen looks whatever the map, on this device.

use serde::{Deserialize, Serialize};

use super::{
    autofind,
    state::{Look, last_look},
};
use crate::storage::{Paths, Stored};

#[derive(Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Screen {
    /// Every map's, but one's under a view that keeps its own.
    pub look: Look,
    sidebar_hidden: bool,
    pins_open: bool,
    /// Lists go by the distance from the player.
    pub nearest: bool,
    /// The user closed the word beside the marker that ties a map.
    pub tie_known: bool,
    pub autofind: autofind::Settings,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Places,
    Pins,
    Hidden,
}

impl Screen {
    pub fn side(&self) -> Side {
        match (self.pins_open, self.sidebar_hidden) {
            (true, _) => Side::Pins,
            (_, true) => Side::Hidden,
            _ => Side::Places,
        }
    }

    pub fn set_side(&mut self, side: Side) {
        self.sidebar_hidden = side != Side::Places;
        self.pins_open = side == Side::Pins;
    }

    /// Older builds kept the layers per map: the first time, the map saved last gives them (blocking: a folder scan).
    pub fn open(paths: &Paths) -> Stored<Self> {
        let first = !paths.map_screen().exists();
        let mut screen = Stored::<Self>::load(paths.map_screen());
        if first && let Some(look) = last_look(paths) {
            screen.edit(|screen| screen.look = look);
        }
        screen
    }
}

#[cfg(test)]
mod tests {
    use std::{
        fs,
        time::{Duration, SystemTime},
    };

    use super::*;
    use crate::{
        map::state::{
            Saved,
            tests::{id, map},
        },
        storage::temp_paths,
    };

    #[test]
    fn the_side_reopens_and_older_screens_keep_their_choice() {
        let mut screen = Screen::default();
        assert_eq!(screen.side(), Side::Places);
        assert_eq!(serde_json::from_str::<Screen>(r#"{"sidebar_hidden":true}"#).unwrap().side(), Side::Hidden);
        for side in [Side::Pins, Side::Places, Side::Hidden] {
            screen.set_side(side);
            let saved = serde_json::to_string(&screen).unwrap();
            assert_eq!(serde_json::from_str::<Screen>(&saved).unwrap().side(), side);
        }
    }

    #[test]
    fn the_map_saved_last_under_no_view_gives_the_layers_once() {
        let paths = temp_paths();
        assert!(Screen::open(&paths).look == Look::default());
        let keep = |name: &str, age: u64, change: fn(&mut Saved)| {
            let mut saved = Saved::load(&paths, &id(name), &map());
            change(&mut saved);
            saved.flush();
            let file = fs::File::options().append(true).open(paths.map_files(&id(name)).view()).unwrap();
            file.set_modified(SystemTime::now() - Duration::from_secs(age)).unwrap();
        };
        keep("old", 30, |saved| saved.view_mut().look.labels = false);
        keep("last", 20, |saved| saved.view_mut().look.clusters = false);
        keep("viewed", 10, |saved| {
            saved.view_mut().look.regions = false;
            saved.save_view("Mine".to_owned(), true);
        });
        fs::create_dir_all(paths.map_files(&id("broken")).dir()).unwrap();
        fs::write(paths.map_files(&id("broken")).view(), "{").unwrap();
        assert!(Screen::open(&paths).look == Look { clusters: false, ..Look::default() });
        keep("old", 0, |_| {});
        assert!(Screen::open(&paths).look == Look { clusters: false, ..Look::default() });
    }
}
