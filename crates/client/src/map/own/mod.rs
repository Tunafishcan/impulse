//! The user's blank maps and calibrations of source maps (`own-maps.json`).

mod calibration;
mod wire;

use std::{cmp::Ordering, collections::HashSet, mem, sync::Arc};

use futures::{
    StreamExt,
    stream::{self, BoxStream},
};
use model::{
    Camera, Capabilities, Failure, FailureKind, Frame, Locale, Map, MapOffer, Maps, Places, Point, Ref, Snapshot, Source, SourceId, Text,
    TileSet, Tiles,
};
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use calibration::Tie;
pub use calibration::{Calibration, Told};
pub use wire::{VERSION as WIRE, readable};

use crate::{
    Registry,
    library::GameId,
    map::state::{delete, live, merge_records, record, stamp, tombstone, touch},
    storage::{Paths, Stored, now, random_hex},
};

const SOURCE: &str = "own";
/// Metres across the plane: twenty kilometres from where the user started is past most worlds' edge.
pub const ACROSS: f64 = 40_000.;
/// A tile's pixel is some 15 cm there, about as on the catalogs' maps.
const DEEPEST: u8 = 10;
const BACKGROUND: u32 = 0x0E1215;

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct File {
    /// Oldest first, as their tabs go.
    maps: Vec<Own>,
    #[serde(rename = "bound")]
    ties: Vec<Tie>,
    // Local evidence only. Forgetting a pick must not transfer its maps to a namesake.
    #[serde(skip_serializing_if = "HashSet::is_empty")]
    local_picks: HashSet<String>,
}

// Pins can leave the account in packs. Forgotten paths need not stay on disk either.
fn game_key(game: &GameId) -> String {
    if let Some(path) = game.picked_path() {
        return format!("exe:{:x}", Sha256::digest(path.as_bytes()));
    }
    let (game, member) = game.anywhere();
    format!("{game}|{member}")
}

struct Owners {
    game: GameId,
    imported: Option<GameId>,
}

impl Owners {
    fn includes(&self, id: &GameId) -> bool {
        self.game.same_anywhere(id) || self.imported.as_ref() == Some(id)
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
struct Own {
    id: String,
    game: GameId,
    name: String,
    /// From the first time the camera was found on it, and never another: the pins lie by it.
    ground: Option<Ground>,
    #[serde(default)]
    updated: u64,
    #[serde(default)]
    deleted: bool,
}

record!(Own, Tie);

/// A `Frame` as kept.
#[derive(Clone, Copy, Serialize, Deserialize)]
struct Ground {
    axes: [usize; 3],
    origin: [f64; 2],
    scale: [f64; 2],
    /// When: of two the earlier stands.
    #[serde(default)]
    begun: u64,
}

impl File {
    fn games(&self) -> impl Iterator<Item = &GameId> {
        self.maps.iter().map(|map| &map.game).chain(self.ties.iter().map(|tie| &tie.game))
    }

    fn remember_pick(&mut self, game: &GameId) {
        if game.picked_suffix().is_some() {
            self.local_picks.insert(game_key(game));
        }
    }

    /// Coordinates a damaged file or another PC may give are dropped, and ties older builds kept get their ids.
    fn mend(&mut self) {
        for own in &mut self.maps {
            own.ground = own.ground.filter(Ground::is_sound);
        }
        let mut ties = mem::take(&mut self.ties);
        // A damaged tombstone must still beat another PC's copy.
        ties.retain(|tie| tie.deleted || tie.is_sound());
        ties.iter_mut().for_each(Tie::reset_id);
        merge_records(&mut self.ties, &ties);
    }
}

/// The game's axes along a plane seen from above, and up; whether the second runs up it.
fn from_above(camera: &Camera) -> ([usize; 3], bool) {
    let [x, y] = [[1, 2], [0, 2], [0, 1]][camera.up];
    // The plane's y grows down: right of a way is a turn from x to y there. Else the world would be mirrored.
    let turn = camera.forward[x] * camera.right[y] - camera.forward[y] * camera.right[x];
    ([x, y, camera.up], turn < 0.)
}

impl PartialEq for Ground {
    fn eq(&self, other: &Self) -> bool {
        self.compare(other).is_eq()
    }
}

impl Ground {
    // Two cameras can start the same map in the same millisecond.
    fn compare(&self, other: &Self) -> Ordering {
        self.begun
            .cmp(&other.begun)
            .then_with(|| self.axes.cmp(&other.axes))
            .then_with(|| self.origin[0].total_cmp(&other.origin[0]))
            .then_with(|| self.origin[1].total_cmp(&other.origin[1]))
            .then_with(|| self.scale[0].total_cmp(&other.scale[0]))
            .then_with(|| self.scale[1].total_cmp(&other.scale[1]))
    }

    fn revision(self) -> String {
        let Self { begun, axes: [a, b, c], origin: [x, y], scale: [w, h] } = self;
        format!("begun-{begun}-{a}{b}{c}-{x:e}-{y:e}-{w:e}-{h:e}")
    }

    fn is_sound(&self) -> bool {
        Frame::are_axes(self.axes) && self.origin.iter().all(|at| at.is_finite()) && self.scale.iter().all(|scale| scale.is_normal())
    }

    /// The camera's place in the middle.
    fn around(camera: &Camera) -> Self {
        let (at, (axes, mirrored)) = (camera.at.map(f64::from), from_above(camera));
        let ([x, y, _], across) = (axes, 1. / (ACROSS * f64::from(camera.metre())));
        let scale = [across, if mirrored { -across } else { across }];
        Self { axes, origin: [0.5 - at[x] * scale[0], 0.5 - at[y] * scale[1]], scale, begun: now() }
    }

    fn frame(self) -> Frame {
        let Self { axes, origin: [x, y], scale: [across, down], .. } = self;
        Frame::straight(axes, Point { x, y }, (across, down))
    }
}

impl Own {
    fn offer(&self) -> MapOffer {
        MapOffer {
            id: Ref::new(&source(), &self.id),
            name: self.name.clone(),
            thumbnail: None,
            revision: self.ground.map(Ground::revision),
        }
    }

    fn map(&self) -> Map {
        let tiles = Tiles { template: None, flipped: false, size: 256, min_zoom: 0, max_zoom: DEEPEST, bounds: None };
        Map {
            tile_sets: vec![TileSet { id: SOURCE.into(), name: Text::Plain(String::new()), tiles }],
            background: BACKGROUND,
            categories: Vec::new(),
            pins: Vec::new(),
            regions: Vec::new(),
            labels: Vec::new(),
            places: Places::Camera,
            frame: self.ground.map(Ground::frame),
            tied_to: None,
            teleport: false,
            unfinished: false,
        }
    }
}

fn source() -> SourceId {
    SourceId::new(SOURCE).expect("a valid source id")
}

/// Each change is saved at once (blocking: a tiny file).
pub struct OwnMaps {
    file: Mutex<Stored<File>>,
    picks: Mutex<HashSet<GameId>>,
}

impl OwnMaps {
    /// Their maps open through `registry` from now on.
    pub fn open(paths: &Paths, registry: &Registry) -> Arc<Self> {
        let mut kept = Stored::<File>::load(paths.own_maps());
        let mut file = File::clone(&kept);
        file.mend();
        if file != *kept {
            *kept.get_mut() = file;
        }
        let own = Arc::new(Self { file: Mutex::new(kept), picks: Mutex::default() });
        registry.add(Capabilities { maps: Some(own.clone()), ..Capabilities::default() });
        own
    }

    pub fn holds(map: &Ref) -> bool {
        map.source().as_str() == SOURCE
    }

    /// A missing definition may still be on its way. Only a tombstone retires the map's data.
    pub fn deleted(&self, map: &Ref) -> bool {
        Self::holds(map) && self.file.lock().maps.iter().any(|own| own.deleted && own.id == map.id())
    }

    /// Remember local picks before a late sync can mistake them for imports.
    pub fn set_picks<'a>(&self, games: impl Iterator<Item = &'a GameId>) -> bool {
        let picked: HashSet<_> = games.filter(|game| game.picked_suffix().is_some()).cloned().collect();
        let mut file = self.file.lock();
        let mut picks = self.picks.lock();
        if *picks == picked {
            return false;
        }
        let new: Vec<_> = picked.difference(&picks).map(game_key).filter(|key| !file.local_picks.contains(key)).collect();
        *picks = picked;
        if !new.is_empty() {
            file.edit(|file| file.local_picks.extend(new));
        }
        true
    }

    fn owners(&self, file: &File, game: &GameId) -> Owners {
        let imported = game.picked_suffix().and_then(|suffix| {
            let picks = self.picks.lock();
            if !picks.contains(game) || picks.iter().any(|other| other != game && other.picked_suffix() == Some(suffix)) {
                return None;
            }
            let mut matches = file.games().filter(|&other| other != game && other.picked_suffix() == Some(suffix));
            let first = matches.next()?;
            (!file.local_picks.contains(&game_key(first)) && matches.all(|other| other == first)).then(|| first.clone())
        });
        Owners { game: game.clone(), imported }
    }

    pub fn of(&self, game: &GameId) -> Vec<MapOffer> {
        let file = self.file.lock();
        let owners = self.owners(&file, game);
        live(&file.maps).filter(|own| owners.includes(&own.game)).map(Own::offer).collect()
    }

    pub fn create(&self, game: &GameId, name: &str) -> Ref {
        let mut file = self.file.lock();
        let own = Own { id: random_hex::<8>(), game: game.clone(), name: name.to_owned(), ground: None, updated: stamp(0), deleted: false };
        let id = own.offer().id;
        file.edit(|file| {
            file.remember_pick(game);
            file.maps.push(own);
        });
        id
    }

    /// Whether it had another name: the same one again would go over a rename on another PC.
    pub fn rename(&self, map: &Ref, name: &str) -> bool {
        let mut file = self.file.lock();
        let other = Self::holds(map) && live(&file.maps).any(|own| own.id == map.id() && own.name != name);
        if other {
            file.edit(|file| touch(&mut file.maps, map.id(), |own| own.name = name.to_owned()));
        }
        other
    }

    /// Only a delete saved to disk may erase the map's data.
    pub fn delete(&self, map: &Ref) -> bool {
        let mut kept = self.file.lock();
        if !Self::holds(map) || !live(&kept.maps).any(|own| own.id == map.id()) {
            return false;
        }
        if let Err(e) = kept.try_edit(|file| delete(&mut file.maps, map.id())) {
            log::warn!("own map not deleted: {e:#}");
            return false;
        }
        true
    }

    /// The map begins where the camera is; `false`: it had begun, and stays as it is.
    pub fn begin(&self, map: &Ref, camera: &Camera) -> bool {
        let mut kept = self.file.lock();
        let Some(at) = kept.maps.iter().position(|own| own.id == map.id() && !own.deleted && own.ground.is_none()) else { return false };
        // No stamp: it merges by itself, and must not undo a rename on another PC.
        kept.edit(|file| file.maps[at].ground = Some(Ground::around(camera)));
        true
    }

    /// The maps of a game whose key moved go along; whether there were any.
    pub fn moved(&self, moved_to: impl Fn(&GameId) -> Option<GameId>) -> bool {
        let mut file = self.file.lock();
        let games = live(&file.maps).map(|own| &own.game).chain(live(&file.ties).map(|tie| &tie.game));
        // Another folder is the same game here.
        let moves = GameId::moves(games, |game| moved_to(game).filter(|to| !to.same_anywhere(game)));
        if moves.is_empty() {
            return false;
        }
        file.edit(|file| {
            let to = |game: &GameId| moves.iter().find(|(from, _)| from == game).map(|(_, to)| to.clone());
            for own in &mut file.maps {
                if let Some(to) = to(&own.game) {
                    (own.game, own.updated) = (to, stamp(own.updated));
                }
            }
            // A tie's id is of its game: the old one goes on every PC, the new one keeps its stamp and may lose to a later.
            let mut moved = Vec::new();
            for tie in file.ties.iter_mut().filter(|tie| !tie.deleted) {
                if let Some(game) = to(&tie.game) {
                    let mut next = tie.clone();
                    next.game = game;
                    moved.push(next);
                    tombstone(tie);
                }
            }
            file.ties.extend(moved);
            file.mend();
        });
        true
    }
}

impl Source for OwnMaps {
    fn id(&self) -> SourceId {
        source()
    }

    fn bundled(&self) -> bool {
        true
    }
}

impl Maps for OwnMaps {
    fn map(&self, offer: &MapOffer, _: &Locale) -> BoxStream<'static, Snapshot<Map>> {
        let map = live(&self.file.lock().maps).find(|own| own.id == offer.id.id()).map(Own::map);
        stream::iter([Snapshot::Fresh(map.ok_or_else(|| Failure::new(FailureKind::NotFound)))]).boxed()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::temp_paths;

    /// Unreal's axes: x ahead, y to the right, z up; `mirrored`: y to the left.
    fn camera(near: f32, mirrored: bool) -> Camera {
        let right = if mirrored { -1. } else { 1. };
        Camera { at: [300., -200., 50.], forward: [0.8, 0., -0.6], right: [0., right, 0.], up: 2, near }
    }

    #[test]
    fn a_map_begins_around_the_camera_and_is_no_mirror_image() {
        for (near, metre) in [(0.05, 1.), (10., 100.)] {
            for mirrored in [false, true] {
                let camera = camera(near, mirrored);
                let frame = Ground::around(&camera).frame();
                let at = camera.at.map(f64::from);
                let middle = frame.to_map(at);
                assert!((middle.x - 0.5).abs() < 1e-9 && (middle.y - 0.5).abs() < 1e-9, "{middle:?}");
                assert_eq!((frame.metre, frame.height(at)), (metre, 50.));
                let [ahead, right] = [camera.forward, camera.right].map(|way| frame.bearing(way.map(f64::from)).unwrap());
                assert!(((right - ahead).sin() - 1.).abs() < 1e-6, "right is a quarter clockwise of ahead");
            }
        }
    }

    #[test]
    fn a_map_is_there_the_next_time_and_begins_once() {
        let (paths, registry) = (temp_paths(), Registry::default());
        let game = GameId::exe("C:\\game.exe".as_ref());
        let maps = OwnMaps::open(&paths, &registry);
        let id = maps.create(&game, "Cave");
        let revision = || OwnMaps::open(&paths, &registry).of(&game).remove(0).revision;
        let empty = revision();
        assert!(maps.begin(&id, &camera(10., false)));
        assert_ne!(empty, revision());
        assert!(!maps.begin(&id, &camera(0.05, true)));
        let frame = OwnMaps::open(&paths, &registry).file.lock().maps[0].map().frame;
        assert_eq!(frame, Some(Ground::around(&camera(10., false)).frame()));

        let moved = GameId::parse("store:steam:1@c:\\g").unwrap();
        assert!(maps.moved(|from| (*from == game).then(|| moved.clone())) && !maps.moved(|_| None));
        assert!(maps.rename(&id, "Cellar") && !maps.rename(&id, "Cellar"));
        let kept = OwnMaps::open(&paths, &registry);
        assert_eq!(kept.of(&moved).iter().map(|offer| (&offer.id, offer.name.as_str())).collect::<Vec<_>>(), [(&id, "Cellar")]);
        kept.delete(&id);
        assert!(kept.of(&moved).is_empty() && kept.of(&game).is_empty());
    }
}
