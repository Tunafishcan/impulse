//! The live game's map for the minimap, whatever page is open: picked, loaded and followed on a board of its
//! own, which shares the big map's copy and the user's state of it when both show the same map.

mod nearby;
mod standing;

use std::{cell::RefCell, path::PathBuf, rc::Rc, sync::Arc, time::Duration};

use anyhow::Result;
use client::{
    Registry,
    library::GameId,
    map::{Place, own::OwnMaps, plane, route::Course, state::UserPin, world::ChosenPins},
    storage::{Paths, Stored},
};
use gpui_kit::{App, AppContext, AsyncApp, Context, Entity, EntityId, EventEmitter, SharedString, Subscription, Task, WeakEntity};
use model::{Frame, Locale, Map, MapOffer, Point, Ref};
use serde::{Deserialize, Serialize};

use super::board::{Board, BoardEvent, Pinned, show};
use crate::{
    Load,
    run::{MapRun, Tracked},
    ui::text::content_locale,
};
pub use nearby::{Face, Nearby, Picture};
pub use standing::{Ground, Standing};

// Tile levels above the map's deepest: where the minimap starts and how far the wheel takes it.
const ZOOM: f64 = 1.;
const ZOOMS: (f64, f64) = (-1., 6.);
// A turn of the wheel is kept once it rests.
const SETTLE: Duration = Duration::from_millis(500);

/// The player moved while a pin is tracked: its strip reads the way again, nothing else of the live map changed.
pub struct Walked;

impl EventEmitter<Walked> for LiveMap {}

/// The pin the player tracks, as the live map has it: its name, and the way to it while the player is placed.
pub struct Tracking {
    pub name: SharedString,
    pub course: Option<Course>,
}

/// Where a map comes from, and how the user ties it to the game.
type Sources = (Arc<Registry>, Arc<OwnMaps>);

/// A live run and the maps that may place its player, the user's choice first.
pub struct LiveRun {
    pub game: GameId,
    pub offers: Vec<MapOffer>,
    pub run: MapRun,
}

#[derive(Serialize, Deserialize)]
#[serde(default)]
struct Kept {
    zoom: f64,
    /// The minimap turns with the player's heading; else north is up.
    heading_up: bool,
    /// The minimap draws the Nearby toast's pin as a selected one.
    accent_nearby: bool,
}

impl Default for Kept {
    fn default() -> Self {
        Self { zoom: ZOOM, heading_up: false, accent_nearby: true }
    }
}

pub struct LiveMap {
    sources: Sources,
    pub(super) board: Entity<Board>,
    big: Entity<Board>,
    nearby: Entity<Nearby>,
    pub(super) tile_dir: PathBuf,
    kept: Stored<Kept>,
    // Whose run is followed, last.
    game: Option<GameId>,
    offers: Vec<MapOffer>,
    // The tracked pin's map: the one the live map holds first, so the HUD can read the way to it.
    prefer: Option<Ref>,
    // The player's place on the map is known now: not in menus and loading screens.
    placed: bool,
    // Why the player is followed.
    shown: bool,
    finds: bool,
    zoom: f64,
    // The pins last standing in the game.
    chosen: RefCell<ChosenPins>,
    pin_names: RefCell<Vec<SharedString>>,
    // The map's tracker.
    _tracked: Option<(EntityId, Subscription)>,
    _load: Task<()>,
    _save: Task<()>,
}

impl LiveMap {
    pub(super) fn new(
        sources: Sources,
        board: Entity<Board>,
        big: Entity<Board>,
        tile_dir: PathBuf,
        paths: &Paths,
        cx: &mut Context<Self>,
    ) -> Self {
        // Every change to the big board's state of a map makes a new copy, and comes with a notify.
        cx.observe(&big, |live, _, cx| live.adopt(cx)).detach();
        // A copy either board installs goes to the other when it shows the same map, so both hold one.
        cx.subscribe(&big, |live, big, event: &BoardEvent, cx| {
            if matches!(event, BoardEvent::Installed { .. }) {
                share(&big, &live.board, cx);
            }
        })
        .detach();
        cx.subscribe(&board, |live, board, event: &BoardEvent, cx| {
            if event.changes_places() {
                live.chosen.get_mut().forget();
                live.pin_names.get_mut().clear();
            }
            match event {
                BoardEvent::Installed { .. } => {
                    share(&board, &live.big, cx);
                    live.track(cx);
                    // The HUD may show it now, with the big board's state of the same map.
                    live.adopt(cx);
                    cx.notify();
                }
                // The tracked pin's distance moves with the player.
                BoardEvent::Moved { fix: true } if board.read(cx).route().is_some() => cx.emit(Walked),
                _ => {}
            }
        })
        .detach();
        let kept = Stored::<Kept>::load(paths.minimap());
        let zoom = kept.zoom;
        let nearby = cx.new(|cx| Nearby::new(board.clone(), cx));
        Self {
            sources,
            board,
            big,
            nearby,
            tile_dir,
            kept,
            game: None,
            offers: Vec::new(),
            prefer: None,
            placed: false,
            shown: false,
            finds: false,
            zoom,
            chosen: RefCell::default(),
            pin_names: RefCell::default(),
            _tracked: None,
            _load: Task::ready(()),
            _save: Task::ready(()),
        }
    }

    /// The map is up and can place the player.
    pub fn ready(&self, cx: &App) -> bool {
        let board = self.board.read(cx);
        // An unfinished tie places nobody. An own map begins once the camera is found.
        let places = |map: &Rc<Map>| map.finds_player() && (map.tied_to.is_none() || map.frame.is_some());
        board.tracker().is_some() && board.map.ready().is_some_and(places)
    }

    /// Known only while some map follows the player.
    pub fn placed(&self) -> bool {
        self.placed
    }

    /// While shown over the game, the minimap follows the player closely.
    pub fn set_shown(&mut self, shown: bool, cx: &mut Context<Self>) {
        self.shown = shown;
        self.watch(cx);
    }

    /// Autofind follows the player with nothing shown too.
    pub(super) fn set_finds(&mut self, finds: bool, cx: &mut Context<Self>) {
        if self.finds != finds {
            self.finds = finds;
            self.watch(cx);
        }
    }

    fn watch(&self, cx: &mut Context<Self>) {
        let open = self.shown || self.finds;
        self.board.update(cx, |board, cx| board.set_open(open, cx));
    }

    /// `reselect`: another content language or another tie, so the search for a map that places the player starts over
    /// even with the same offers.
    pub(super) fn set_run(&mut self, run: Option<LiveRun>, reselect: bool, cx: &mut Context<Self>) {
        let Some(LiveRun { game, offers, run }) = run else {
            // No run followed, none to follow: an unrelated event leaves the board as it is.
            if !self.board.read(cx).running() && self.offers.is_empty() {
                return;
            }
            (self.offers, self.placed, self._tracked, self._load) = (Vec::new(), false, None, Task::ready(()));
            self.chosen.get_mut().forget();
            self.pin_names.get_mut().clear();
            self.nearby.update(cx, |nearby, cx| nearby.dismiss(cx));
            self.board.update(cx, |board, cx| {
                board.forget();
                board.set_run(None, cx);
            });
            return cx.notify();
        };
        self.nearby.update(cx, |nearby, cx| nearby.follow(run.eye.entity_id(), cx));
        if self.board.update(cx, |board, cx| board.set_run(Some(run), cx)) {
            self.track(cx);
        }
        let game = Some(game);
        if reselect || (&game, &offers) != (&self.game, &self.offers) {
            (self.game, self.offers) = (game, offers);
            self.load(cx);
        }
    }

    /// Tells only when the player comes or goes, not each fix.
    fn track(&mut self, cx: &mut Context<Self>) {
        let tracker = self.board.read(cx).tracker().cloned();
        if tracker.as_ref().map(Entity::entity_id) == self._tracked.as_ref().map(|(tracker, _)| *tracker) {
            return;
        }
        self.placed = tracker.as_ref().is_some_and(|tracker| tracker.read(cx).last().is_some());
        self._tracked = tracker.map(|tracker| {
            let told = cx.subscribe(&tracker, |live, source, _: &Tracked, cx| {
                let placed = source.read(cx).last().is_some();
                if placed != live.placed {
                    live.placed = placed;
                    cx.notify();
                }
            });
            (tracker.entity_id(), told)
        });
        cx.notify();
    }

    /// The tracked pin's map first, then the rest in order, until one can place the player.
    fn load(&mut self, cx: &mut Context<Self>) {
        let mut offers = self.offers.clone();
        put_first(&mut offers, self.prefer.as_ref());
        let (sources, board, big) = (self.sources.clone(), self.board.downgrade(), self.big.downgrade());
        let (game, locale) = (self.game.clone(), content_locale(cx));
        self._load = cx.spawn(async move |live, cx| {
            let _ = load(live, board, big, sources, (game.as_ref(), offers), &locale, cx).await;
        });
    }

    /// Tracking `map`, which the live map then holds first, or no longer: back to the first in order.
    pub(super) fn prefer(&mut self, map: Option<Ref>, cx: &mut Context<Self>) {
        if self.prefer == map {
            return;
        }
        self.prefer = map;
        let first = match &self.prefer {
            Some(map) => self.offers.iter().find(|offer| offer.id == *map),
            None => self.offers.first(),
        };
        if first.is_some_and(|offer| self.board.read(cx).id() != Some(&offer.id)) {
            self.load(cx);
        }
    }

    pub(super) fn sources_changed(&mut self, changed: &[model::SourceId], cx: &mut Context<Self>) {
        if self.board.read(cx).id().is_some_and(|id| changed.contains(id.source())) {
            self.board.update(cx, |board, _| board.forget());
            self.load(cx);
        }
    }

    /// Takes the big board's state of the same map; only that board writes it.
    fn adopt(&mut self, cx: &mut Context<Self>) {
        let (big, board) = (self.big.read(cx), self.board.read(cx));
        let ready = |board: &Board| matches!(board.map, Load::Ready(_));
        let same = board.id().is_some() && big.id() == board.id() && ready(big) && ready(board);
        if !same || Rc::ptr_eq(&big.saved, &board.saved) {
            return;
        }
        let saved = big.saved.clone();
        self.board.update(cx, |board, cx| board.adopt(saved, cx));
    }

    /// The camera's span for tiles at most `max_zoom` deep at the kept zoom; `tile` is a tile's side in view pixels.
    pub(super) fn span(&self, max_zoom: u8, tile: f64) -> f64 {
        tile * 2f64.powf(f64::from(max_zoom) - self.zoom)
    }

    pub fn nearby(&self) -> &Entity<Nearby> {
        &self.nearby
    }

    pub(super) fn set_nearby(&self, on: bool, cx: &mut App) {
        self.nearby.update(cx, |nearby, cx| nearby.set_on(on, cx));
    }

    pub fn heading_up(&self) -> bool {
        self.kept.heading_up
    }

    pub fn set_heading_up(&mut self, on: bool, cx: &mut Context<Self>) {
        self.kept.edit(|kept| kept.heading_up = on);
        cx.notify();
    }

    pub fn accents_nearby(&self) -> bool {
        self.kept.accent_nearby
    }

    pub fn set_accents_nearby(&mut self, on: bool, cx: &mut Context<Self>) {
        self.kept.edit(|kept| kept.accent_nearby = on);
        cx.notify();
    }

    /// The tracked pin, while the live map holds its map.
    pub fn tracking(&self, cx: &App) -> Option<Tracking> {
        let board = self.board.read(cx);
        let to = board.routed()?;
        Some(Tracking { name: to.name.to_owned().into(), course: board.course(&to) })
    }

    /// Whether a pin is tracked on the live map.
    pub fn tracks(&self, cx: &App) -> bool {
        self.board.read(cx).route().is_some()
    }

    /// The Nearby toast's pin, while the minimap marks it.
    pub(super) fn accented<'a>(&self, cx: &'a App) -> Option<&'a Pinned> {
        let nearby = self.nearby.read(cx);
        nearby.toast().filter(|_| self.kept.accent_nearby).map(|toast| &toast.spot.pin)
    }

    /// Closer for more `levels`, further for fewer.
    pub(super) fn zoom_by(&mut self, levels: f64, cx: &mut Context<Self>) {
        self.zoom = (self.zoom - levels).clamp(ZOOMS.0, ZOOMS.1);
        let zoom = self.zoom;
        self._save = cx.spawn(async move |live, cx| {
            cx.background_executor().timer(SETTLE).await;
            let _ = live.update(cx, |live, _| live.kept.edit(|kept| kept.zoom = zoom));
        });
        cx.notify();
    }
}

/// Measure from the game position, which can differ from the point a catalog draws.
fn candidates<'a>(
    map: &'a Map,
    frame: &Frame,
    mine: impl Iterator<Item = &'a UserPin>,
    heightless: bool,
) -> impl Iterator<Item = (Point, Place)> {
    let pins = map.pins.iter().enumerate().map(|(i, pin)| (pin.at, pin.position, Place::Map(i)));
    let marks = mine.map(move |pin| (plane(pin.at), pin.position_on(map), Place::Mine(pin.id.clone())));
    pins.chain(marks)
        .filter(move |(_, position, _)| heightless || position.is_some())
        .map(move |(at, position, place)| (frame.lies(at, position), place))
}

/// `map`'s offer first, the rest in order.
pub(super) fn put_first(offers: &mut [MapOffer], map: Option<&Ref>) {
    if let Some(at) = offers.iter().position(|offer| Some(&offer.id) == map) {
        offers[..=at].rotate_right(1);
    }
}

/// `to` shows the map `from` just installed: it takes the same copy.
pub(super) fn share(from: &Entity<Board>, to: &Entity<Board>, cx: &mut App) -> bool {
    let from = from.read(cx);
    let target = to.read(cx);
    if from.asked().is_none() || from.asked() != target.asked() {
        return false;
    }
    let Some(shared) = from.shared() else { return false };
    if !target.map.ready().is_some_and(|map| Rc::ptr_eq(map, &shared.map)) {
        to.update(cx, |board, cx| board.share(shared, cx));
    }
    true
}

/// Loads `offers` in order until one can place the player; none can: the last is let go of.
async fn load(
    live: WeakEntity<LiveMap>,
    board: WeakEntity<Board>,
    big: WeakEntity<Board>,
    (registry, own): Sources,
    (game, offers): (Option<&GameId>, Vec<MapOffer>),
    locale: &Locale,
    cx: &mut AsyncApp,
) -> Result<()> {
    for offer in offers {
        if board.read_with(cx, |board, _| board.settled_on(&offer, game, locale))? && live.read_with(cx, |live, cx| live.ready(cx))? {
            return Ok(());
        }
        let shared = big.read_with(cx, |big, _| big.loaded(&offer, game, locale))?;
        board.update(cx, |board, cx| board.pending(&offer, game.cloned(), locale.clone(), cx))?;
        // The big board's copy; a load of its own unless the big board's is done.
        if !board.update(cx, |board, cx| board.take(shared, cx))? {
            show(&board, own.load(&registry, game, &offer, locale), cx).await?;
        }
        if live.read_with(cx, |live, cx| live.ready(cx))? {
            return Ok(());
        }
    }
    board.update(cx, |board, _| board.forget())?;
    live.update(cx, |_, cx| cx.notify())
}

#[cfg(test)]
mod tests {
    use client::map::state::Saved;
    use model::Places;

    use super::*;
    use crate::map::fixture::{blank, pin};

    #[test]
    fn live_candidates_project_only_this_games_positions_and_skip_missing_heights_on_request() {
        let a = Map { places: Places::Camera, tied_to: Some("a".into()), ..blank() };
        let mut b = Map { places: Places::Camera, tied_to: Some("b".into()), ..blank() };
        let mut saved = Saved::default();
        let at = Point { x: 0.5, y: 0.5 };
        let foreign = saved.add_pin(at, Some((&a, [0.5, 7., 0.5])), String::new(), None);
        let local = saved.add_pin(at, Some((&b, [0.5, 4., 0.5])), String::new(), None);
        b.pins = vec![pin(0.1, 0.2); 5000];
        b.pins[0].position = Some([0.25, 8., 0.5]);
        b.frame.as_mut().unwrap().origin.x = 0.25;
        let frame = b.frame.as_ref().unwrap();
        let visited = std::cell::Cell::new(0);
        let mine = saved.pins().inspect(|_| visited.set(visited.get() + 1));
        let mut pins = candidates(&b, frame, mine, false);
        assert_eq!(pins.next(), Some((at, Place::Map(0))));
        assert_eq!(visited.get(), 0);
        assert_eq!(pins.next(), Some((Point { x: 0.75, y: 0.5 }, Place::Mine(local))));
        assert_eq!(pins.next(), None);
        assert_eq!(visited.get(), 2);
        let mut all = candidates(&b, frame, saved.pins(), true);
        assert_eq!(all.nth(5000), Some((at, Place::Mine(foreign))));
    }
}
