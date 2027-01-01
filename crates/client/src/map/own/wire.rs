//! The user's own maps and ties as the sync carries them between their PCs: whole records, the later change wins.

use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};

use super::{File, Ground, OwnMaps};
use crate::map::state::{MAX_STAMP, Record, merge_records};

/// The wire's format: a document of a newer one is left as it is.
pub const VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
struct Wire {
    v: u32,
    #[serde(flatten)]
    file: File,
}

impl Wire {
    fn parse(document: &[u8]) -> Result<Self> {
        let wire: Self = serde_json::from_slice(document)?;
        let stamps = wire.file.maps.iter().map(Record::updated).chain(wire.file.ties.iter().map(Record::updated));
        ensure!(stamps.max() <= Some(MAX_STAMP), "a record of an odd stamp");
        Ok(wire)
    }
}

/// Whether `document`, of this format or an older one, is one `OwnMaps::merge` takes.
pub fn readable(document: &[u8]) -> Result<()> {
    Wire::parse(document).map(drop)
}

impl OwnMaps {
    /// What this PC holds, for its others; empty when that is nothing.
    pub fn document(&self) -> Vec<u8> {
        let mut file = File::clone(&self.file.lock());
        file.local_picks.clear();
        if file == File::default() {
            return Vec::new();
        }
        serde_json::to_vec(&Wire { v: VERSION, file }).unwrap_or_default()
    }

    /// Takes in the other PCs' `documents`; whether anything here changed.
    pub fn merge(&self, documents: &[Vec<u8>]) -> Result<bool> {
        let wires = documents.iter().map(|document| Wire::parse(document)).collect::<Result<Vec<_>>>()?;
        let mut kept = self.file.lock();
        let mut file = File::clone(&kept);
        wires.into_iter().for_each(|wire| file.merge(wire.file));
        if file == **kept {
            // A change whose save failed is in `document`: it is acknowledged only once it is on disk.
            kept.try_flush()?;
            return Ok(false);
        }
        kept.try_edit(|kept| *kept = file)?;
        Ok(true)
    }
}

impl File {
    fn merge(&mut self, mut theirs: Self) {
        theirs.mend();
        // Two PCs may have begun one map: where it began first it stays, whoever named it last.
        for their in &mut theirs.maps {
            if let Some(our) = self.maps.iter_mut().find(|our| our.id == their.id) {
                let first = [our.ground, their.ground].into_iter().flatten().min_by(Ground::compare);
                (our.ground, their.ground) = (first, first);
                // A map id is never reused. An offline rename cannot undo its deletion.
                our.deleted |= their.deleted;
                their.deleted = our.deleted;
            }
        }
        merge_records(&mut self.maps, &theirs.maps);
        merge_records(&mut self.ties, &theirs.ties);
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use model::{Camera, MapOffer, Point, Ref, StoreId};

    use super::*;
    use crate::{Registry, library::GameId, storage::temp_paths};

    fn game(folder: &str) -> GameId {
        GameId::store(&StoreId::parse("steam:1").unwrap(), Path::new(folder))
    }

    fn camera(at: [f32; 3]) -> Camera {
        Camera { at, forward: [1., 0., 0.], right: [0., 1., 0.], up: 2, near: 10. }
    }

    fn names(maps: &OwnMaps, game: &GameId) -> Vec<String> {
        maps.of(game).into_iter().map(|offer| offer.name).collect()
    }

    /// Both ways, each from what the other had before; the two end alike.
    fn exchange(a: &OwnMaps, b: &OwnMaps) {
        let given = |maps: &OwnMaps| Some(maps.document()).filter(|document| !document.is_empty()).into_iter().collect::<Vec<_>>();
        let (from_a, from_b) = (given(a), given(b));
        a.merge(&from_b).unwrap();
        b.merge(&from_a).unwrap();
        assert!(!a.merge(&given(b)).unwrap() && !b.merge(&given(a)).unwrap());
    }

    #[test]
    fn a_map_made_on_one_pc_is_the_games_on_another_and_a_delete_goes_along() {
        let (a_paths, b_paths) = (temp_paths(), temp_paths());
        let open = |paths: &crate::storage::Paths| OwnMaps::open(paths, &Registry::default());
        let (a, b) = (open(&a_paths), open(&b_paths));
        let (here, there) = (game(r"D:\Games\Echoes"), game(r"C:\Echoes"));
        let cave = a.create(&here, "Cave");
        exchange(&a, &b);
        assert_eq!(names(&b, &there), ["Cave"]);

        // Begun on one while the other names it: both hold.
        assert!(a.begin(&cave, &camera([100., 0., 0.])));
        b.rename(&cave, "Cellar");
        exchange(&a, &b);
        assert_eq!((names(&a, &here), a.of(&here)), (vec!["Cellar".to_owned()], b.of(&there)));
        assert!(!b.begin(&cave, &camera([900., 0., 0.])), "it began on the other");

        assert!(a.delete(&cave));
        assert!(b.rename(&cave, "Offline") && b.rename(&cave, "Vault"));
        exchange(&a, &b);
        assert!(names(&b, &there).is_empty() && b.deleted(&cave) && a.deleted(&cave));
        assert!(names(&open(&b_paths), &there).is_empty(), "and it is on disk");
    }

    #[test]
    fn the_earliest_frame_wins_even_when_two_pcs_begin_in_one_millisecond() {
        let game = game("d:/x");
        for (second, winner) in [(11, 0), (10, 1)] {
            let (a_paths, b_paths, registry) = (temp_paths(), temp_paths(), Registry::default());
            let (a, b) = (OwnMaps::open(&a_paths, &registry), OwnMaps::open(&b_paths, &registry));
            let cave = a.create(&game, "Cave");
            exchange(&a, &b);
            for (pc, x, begun) in [(&a, 0., 10), (&b, 1_000_000., second)] {
                assert!(pc.begin(&cave, &camera([x, 0., 0.])));
                pc.file.lock().edit(|file| file.maps[0].ground.as_mut().unwrap().begun = begun);
            }
            let frame = |pc: &OwnMaps| pc.file.lock().maps[0].map().frame.unwrap();
            let expected = frame([&a, &b][winner]);
            assert_ne!(a.of(&game)[0].revision, b.of(&game)[0].revision);
            exchange(&a, &b);
            assert_eq!(frame(&a), expected);
            assert_eq!(frame(&b), expected);
            assert_eq!(a.of(&game), b.of(&game));
        }
    }

    fn count(maps: &OwnMaps, game: &GameId) -> Option<usize> {
        Some(maps.told(game, &Ref::parse("wiki:bay").unwrap())?.places.len())
    }

    #[test]
    fn a_tie_goes_along_and_one_removed_stays_removed() {
        let (a_paths, b_paths, registry) = (temp_paths(), temp_paths(), Registry::default());
        let (a, b) = (OwnMaps::open(&a_paths, &registry), OwnMaps::open(&b_paths, &registry));
        let [here, there] =
            [r"D:\Games\Echoes", r"C:\Echoes"].map(|folder| GameId::parse(&format!("{}|test:member", game(folder))).unwrap());
        let offer = MapOffer { id: Ref::parse("wiki:bay").unwrap(), name: "Bay".into(), thumbnail: None, revision: None };
        a.start_calibration(&here, &offer);
        a.add_point(&here, &offer.id, &camera([0., 0., 0.]), Point { x: 0.1, y: 0.1 });
        a.add_point(&here, &offer.id, &camera([50_000., 0., 0.]), Point { x: 0.6, y: 0.1 });
        let wire: serde_json::Value = serde_json::from_slice(&a.document()).unwrap();
        assert_eq!(wire["bound"][0]["map"], "wiki:bay");
        exchange(&a, &b);
        let mut copy = crate::map::state::tests::map();
        b.calibration(&there, &offer.id, &copy).unwrap().apply(&mut copy);
        assert!(copy.frame.is_some());
        assert_eq!(copy.tied_to.as_deref(), Some("store:steam:1|test:member"));
        assert!(a.calibration(&here, &offer.id, &copy).is_none());
        b.untie(&there, &offer.id);
        exchange(&a, &b);
        a.calibration(&here, &offer.id, &copy).unwrap().apply(&mut copy);
        assert!(copy.untied() && copy.tied_to.is_none());
        a.start_calibration(&here, &offer);
        exchange(&a, &b);
        assert_eq!(count(&b, &there), Some(0));
    }

    #[test]
    fn a_tie_whose_game_moved_leaves_no_copy_that_comes_back() {
        let (a_paths, b_paths, registry) = (temp_paths(), temp_paths(), Registry::default());
        let (a, b) = (OwnMaps::open(&a_paths, &registry), OwnMaps::open(&b_paths, &registry));
        let (record, install) = (GameId::parse("wand:1").unwrap(), game("d:/x"));
        let offer = MapOffer { id: Ref::parse("wiki:bay").unwrap(), name: "Bay".into(), thumbnail: None, revision: None };
        a.start_calibration(&record, &offer);
        a.add_point(&record, &offer.id, &camera([0.; 3]), Point { x: 0.1, y: 0.1 });
        exchange(&a, &b);
        let move_there = || a.moved(|game| (*game == record).then(|| install.clone()));
        assert!(move_there());
        exchange(&a, &b);
        assert_eq!((count(&b, &record), count(&b, &install)), (None, Some(1)));
        assert!(!move_there());
        a.untie(&install, &offer.id);
        exchange(&a, &b);
        assert_eq!((count(&a, &install), count(&b, &install)), (None, None));
    }

    #[test]
    fn a_document_of_odd_coordinates_or_stamps_takes_nothing_along() {
        let (paths, registry) = (temp_paths(), Registry::default());
        let maps = OwnMaps::open(&paths, &registry);
        let document = |ground: &str, updated: u64| {
            format!(r#"{{"v":1,"maps":[{{"id":"a","game":"wand:1","name":"A","ground":{ground},"updated":{updated}}}]}}"#).into_bytes()
        };
        assert!(readable(&document("null", u64::MAX)).is_err() && readable(b"{").is_err() && readable(&document("null", 1)).is_ok());
        for ground in [
            r#"{"axes":[3,0,1],"origin":[0,0],"scale":[1,1]}"#,
            r#"{"axes":[0,0,1],"origin":[0,0],"scale":[1,1]}"#,
            r#"{"axes":[0,1,2],"origin":[0,0],"scale":[0,1]}"#,
        ] {
            maps.merge(&[document(ground, 1)]).unwrap();
            assert_eq!(maps.of(&GameId::parse("wand:1").unwrap())[0].revision, None, "{ground}");
        }
    }
}
