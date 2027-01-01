//! Camera discovery and tracking belong to the game, not to any one map or trainer.

use std::time::Duration;

use client::{
    camera::{Cameras, Fit, Fitting, Hang, Orbit},
    library::GameId,
    storage::Paths,
};
use futures::StreamExt;
use gpui_kit::{App, Context, Entity, EventEmitter, Subscription, Task};
use i18n::Key;
use model::{CanvasEvent, Sight};

use crate::{
    overlay::{
        Layer,
        cards::notes::Notes,
        in_game::{InGame, InGameEvent},
    },
    run::{GameEvent, MapRun, Runs, Tracked, Tracker},
    trainer::Trainers,
    ui::key,
};

const TRACK_INTERVAL: Duration = Duration::from_millis(50);
const OFFSET_TOLERANCE: f32 = 0.25;

/// A new scene needs a fresh atlas.
pub(super) struct WorldOpened;

pub(in crate::overlay) struct GameCamera {
    in_game: Entity<InGame>,
    layer: Entity<Layer>,
    runs: Entity<Runs>,
    trainers: Entity<Trainers>,
    notes: Entity<Notes>,
    cameras: Cameras,
    session: Option<CameraSession>,
    unavailable: bool,
    hud_open: bool,
}

struct CameraSession {
    game: GameId,
    run: MapRun,
    fit: Option<Fit>,
    fitting: Fitting,
    camera_offset: Option<Hang>,
    orbit: Orbit,
    search: Option<Search>,
    _trackers: Vec<Subscription>,
}

#[derive(Clone, Copy, PartialEq)]
enum Status {
    Searching,
    Found,
    NotFound,
}

struct Search {
    status: Status,
    look_around: bool,
    _events: Task<()>,
    _tracking: Task<()>,
}

impl EventEmitter<WorldOpened> for GameCamera {}

impl CameraSession {
    fn wanted(&self, cx: &App) -> bool {
        self.run.eyes().any(|tracker| tracker.read(cx).wanted())
    }

    fn awaited(&self, cx: &App) -> bool {
        self.run.eyes().any(|tracker| tracker.read(cx).awaited())
    }

    fn trainer_tracker<'a>(&self, cx: &'a App) -> Option<&'a Tracker> {
        self.run.trainer_tracker().map(|tracker| tracker.read(cx)).filter(|tracker| tracker.wanted())
    }

    // A trainer in a menu has no player and there is no camera to find.
    fn playing(&self, cx: &App) -> bool {
        self.trainer_tracker(cx).is_none_or(|tracker| tracker.last().is_some())
    }
}

impl GameCamera {
    pub fn new(
        layer: &Entity<Layer>,
        (runs, trainers): (&Entity<Runs>, &Entity<Trainers>),
        notes: &Entity<Notes>,
        paths: &Paths,
        cx: &mut Context<Self>,
    ) -> Self {
        let in_game = layer.read(cx).in_game.clone();
        cx.subscribe(&in_game, |camera, _, event: &InGameEvent, cx| {
            match event {
                InGameEvent::Canvas(CanvasEvent::Input { .. }) => return,
                InGameEvent::Gone => {
                    camera.stop(cx);
                    camera.session = None;
                }
                _ => {}
            }
            camera.unavailable = false;
            let in_game = camera.in_game.read(cx);
            if in_game.world_over() && in_game.size().is_some() {
                camera.stop(cx);
            }
            camera.sync_activation(cx);
        })
        .detach();
        cx.subscribe(runs, |camera, _, _: &GameEvent, cx| {
            camera.unavailable = false;
            camera.sync_activation(cx);
        })
        .detach();
        cx.observe(runs, |camera, _, cx| camera.sync_activation(cx)).detach();
        // A prompt suppressed by the HUD can show once the player returns.
        cx.observe(layer, |camera, layer, cx| {
            let open = layer.read(cx).is_over();
            if std::mem::replace(&mut camera.hud_open, open) && !open {
                camera.returned(cx);
            }
        })
        .detach();
        Self {
            in_game,
            layer: layer.clone(),
            runs: runs.clone(),
            trainers: trainers.clone(),
            notes: notes.clone(),
            cameras: Cameras::load(paths),
            session: None,
            unavailable: false,
            hud_open: false,
        }
    }

    fn returned(&mut self, cx: &mut Context<Self>) {
        let awaited = self.session.as_ref().is_some_and(|session| session.awaited(cx));
        if awaited && self.status() == Some(Status::NotFound) {
            self.stop(cx);
            self.sync_activation(cx);
        }
        let Some(search) = self.session.as_mut().and_then(|session| session.search.as_mut()) else { return };
        search.look_around |= awaited && search.status == Status::Searching;
        if search.look_around {
            self.notes.update(cx, |notes, cx| notes.look_around(cx));
        }
    }

    fn status(&self) -> Option<Status> {
        Some(self.session.as_ref()?.search.as_ref()?.status)
    }

    pub fn status_text(&self, cx: &App) -> Key {
        match self.status() {
            None if self.session.as_ref().is_some_and(|session| !session.wanted(cx)) => key::OVERLAY_WORLD_NEEDS,
            None if !self.unavailable => key::OVERLAY_WORLD_WAITS,
            Some(Status::Searching) => key::OVERLAY_WORLD_LOOKS,
            Some(Status::Found) => key::OVERLAY_WORLD_SEES,
            None | Some(Status::NotFound) => key::OVERLAY_WORLD_UNFOUND,
        }
    }

    pub fn found(&self) -> bool {
        self.status() == Some(Status::Found)
    }

    pub fn fit(&self) -> Option<Fit> {
        self.session.as_ref()?.fit
    }

    pub fn learned_player_distance(&self, cx: &App) -> Option<f32> {
        let session = self.session.as_ref()?;
        if session.trainer_tracker(cx).is_some() || self.trainers.read(cx).game_profile(&session.game).behind.is_some() {
            return None;
        }
        Some(session.camera_offset?.behind)
    }

    pub fn can_find(&self, cx: &App) -> bool {
        self.session.as_ref().is_some_and(|session| session.wanted(cx))
    }

    /// The user asked to find the camera again, ignoring the saved paths.
    pub fn find(&mut self, cx: &mut Context<Self>) {
        let Some(session) = &mut self.session else { return };
        if session.trainer_tracker(cx).is_some() {
            (session.fit, session.fitting) = (None, Fitting::default());
        }
        let playing = session.playing(cx);
        self.cameras.edit(&session.game, |camera| camera.paths = Default::default());
        self.unavailable = false;
        self.stop(cx);
        if playing {
            self.start(true, cx);
        }
        self.layer.read(cx).leave();
    }

    fn sync_activation(&mut self, cx: &mut Context<Self>) {
        let available = self.in_game.read(cx).opens_world(cx);
        let Some((game, run)) = self.runs.read(cx).live_run().filter(|_| available) else {
            self.stop(cx);
            self.session = None;
            return self.runs.update(cx, |runs, cx| runs.set_fitted(false, cx));
        };
        // Changing trainers rewires the trackers, not the camera search or the orbit samples.
        if let Some(session) = self.session.as_mut().filter(|session| session.run.eye == run.eye) {
            if session.run != run {
                if session.run.trainer_tracker() != run.trainer_tracker() {
                    session.fitting = Fitting::default();
                }
                session._trackers = Self::subscribe(&run, cx);
                session.run = run;
            }
        } else {
            let game = game.clone();
            self.stop(cx);
            let client::camera::Camera { fit, camera_offset, .. } = self.cameras.of(&game);
            self.session = Some(CameraSession {
                game,
                _trackers: Self::subscribe(&run, cx),
                run,
                fit,
                fitting: Fitting::default(),
                camera_offset,
                orbit: Orbit::new(camera_offset.is_some()),
                search: None,
            });
        }
        let Some(session) = &self.session else { return };
        let fitted = session.fit.is_some() && session.run.trainer_tracker().is_none();
        if fitted != session.run.fitted.is_some() {
            return self.runs.update(cx, |runs, cx| runs.set_fitted(fitted, cx));
        }
        let wanted = session.wanted(cx);
        match self.status() {
            None if wanted && !self.unavailable && session.playing(cx) => self.start(false, cx),
            // A found camera is cheap to follow and a later map needs it at once.
            Some(Status::Found) => {}
            Some(_) if !wanted || session.trainer_tracker(cx).is_some_and(Tracker::lost) => self.stop(cx),
            _ => {}
        }
    }

    fn subscribe(run: &MapRun, cx: &mut Context<Self>) -> Vec<Subscription> {
        let mut trackers: Vec<_> = run.eyes().map(|tracker| cx.observe(tracker, |camera, _, cx| camera.sync_activation(cx))).collect();
        if let Some(tracker) = run.trainer_tracker() {
            trackers.push(cx.observe(tracker, |camera, _, cx| camera.sync_activation(cx)));
            trackers.push(cx.subscribe(tracker, |camera, tracker, _: &Tracked, cx| {
                camera.sync_activation(cx);
                if let Some(place) = tracker.read(cx).place() {
                    camera.fit_position(place, cx);
                }
            }));
        }
        trackers
    }

    fn stop(&mut self, cx: &mut Context<Self>) {
        let Some(search) = self.session.as_mut().and_then(|session| session.search.take()) else { return };
        if search.look_around {
            self.notes.update(cx, |notes, cx| notes.world_left(cx));
        }
        self.in_game.update(cx, |in_game, _| in_game.close_world());
        self.clear_trackers(cx);
        cx.notify();
    }

    fn start(&mut self, now: bool, cx: &mut Context<Self>) {
        let Some(session) = &mut self.session else { return };
        let paths = self.cameras.of(&session.game).paths;
        let mut sights = match self.in_game.update(cx, |in_game, cx| in_game.open_world(&paths, now, cx)) {
            Ok(sights) => sights,
            Err(failure) => {
                self.unavailable = true;
                log::warn!("the game's camera is not looked for: {failure}");
                return cx.notify();
            }
        };
        log::debug!("the game's camera is looked for, by {} ways known", paths.len());
        let events = cx.spawn(async move |camera, cx| {
            while let Some(sight) = sights.next().await {
                if camera.update(cx, |camera, cx| camera.on_sight(sight, cx)).is_err() {
                    return;
                }
            }
            camera
                .update(cx, |camera, cx| {
                    camera.unavailable = true;
                    camera.stop(cx);
                })
                .ok();
        });
        let tracking = cx.spawn(async move |camera, cx| {
            while camera.update(cx, |camera, cx| camera.track(cx)).is_ok() {
                cx.background_executor().timer(TRACK_INTERVAL).await;
            }
        });
        session.search = Some(Search { status: Status::Searching, look_around: false, _events: events, _tracking: tracking });
        cx.emit(WorldOpened);
        cx.notify();
    }

    fn on_sight(&mut self, sight: Sight, cx: &mut Context<Self>) {
        let Some(session) = &mut self.session else { return };
        let awaited = session.awaited(cx);
        let Some(search) = &mut session.search else { return };
        log::debug!("the game's camera: {sight:?}");
        match sight {
            Sight::Turn => {
                search.look_around = true;
                self.notes.update(cx, |notes, cx| notes.look_around(cx));
            }
            Sight::Found => {
                search.status = Status::Found;
                if std::mem::take(&mut search.look_around) || awaited {
                    self.notes.update(cx, |notes, cx| notes.world_found(cx));
                }
            }
            Sight::Lost => {
                search.status = Status::Searching;
                self.clear_trackers(cx);
                self.sync_activation(cx);
            }
            Sight::Unfound => {
                (search.status, search.look_around) = (Status::NotFound, false);
                self.notes.update(cx, |notes, cx| notes.world_unfound(cx));
            }
            Sight::Paths(paths) => self.cameras.edit(&session.game, |camera| camera.paths = paths),
        }
        cx.notify();
    }

    fn track(&mut self, cx: &mut App) {
        let camera = self.in_game.read(cx).scene().and_then(|scene| scene.camera());
        let (Some(session), Some(camera)) = (&mut self.session, camera) else { return };
        if let Some(offset) =
            session.orbit.add(camera).filter(|offset| session.camera_offset.is_none_or(|old| !old.near(*offset, OFFSET_TOLERANCE)))
        {
            log::info!("the player is from the camera, in metres: {offset:?}");
            session.camera_offset = Some(offset);
            self.cameras.edit(&session.game, |camera| camera.camera_offset = Some(offset));
        }
        let picked = self.trainers.read(cx).game_profile(&session.game).behind;
        let picked = picked.map(|behind| Hang { behind: behind.into(), aside: 0. });
        let Hang { behind, aside } = picked.or(session.camera_offset).unwrap_or_default();
        let camera = camera.ahead(behind, aside);
        session.run.eye.update(cx, |eye, cx| eye.saw(Some(camera), cx));
        if let Some(tracker) = session.run.trainer_tracker() {
            tracker.update(cx, |tracker, cx| tracker.look(session.fit.map(|fit| fit.way(camera.forward)), cx));
        }
        if let (Some(fitted), Some(fit)) = (&session.run.fitted, session.fit) {
            let [at, forward] = [fit.to_game(camera.at), fit.way(camera.forward)].map(|point| point.map(|v| v as f32));
            fitted.update(cx, |fitted, cx| fitted.saw(Some(model::Camera { at, forward, ..camera }), cx));
        }
    }

    fn clear_trackers(&self, cx: &mut App) {
        let Some(session) = &self.session else { return };
        for eye in session.run.eyes() {
            eye.update(cx, |eye, cx| eye.saw(None, cx));
        }
        if let Some(tracker) = session.run.trainer_tracker() {
            tracker.update(cx, |tracker, cx| tracker.look(None, cx));
        }
    }

    fn fit_position(&mut self, place: [f64; 3], cx: &mut Context<Self>) {
        let camera = self.in_game.read(cx).scene().and_then(|scene| scene.camera());
        let (Some(session), Some(camera)) = (&mut self.session, camera) else { return };
        session.fitting.add(place, camera.at);
        let fit = session.fitting.fit(session.fit);
        if std::mem::replace(&mut session.fit, fit) == fit {
            return;
        }
        let off = fit.map(|fit| session.fitting.off(&fit));
        log::info!("the camera at {:?}, the player at {place:?}: {fit:?}, off by {off:?}", camera.at);
        // A lost fit can be a cutscene; keep the last good one for the next run.
        if fit.is_some() {
            self.cameras.edit(&session.game, |camera| camera.fit = fit);
        }
    }
}
