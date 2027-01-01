//! A game played with no trainer: found or started, then followed until its process exits. Trainers may join it.

use client::{
    library::{self, Game, GameId},
    run::{self, GameSession, Site, Stage},
};
use gpui_kit::{App, Context, Task};
use model::{Failure, FailureKind, Launch};

use crate::run::{Failed, GameEvent, Intent, RunEvent, Runs};

pub(in crate::run) struct Opening {
    pub game: GameId,
    pub stage: Stage,
    hold: library::Hold,
    _task: Task<()>,
}

/// Keeps a play going with no trainer in it.
pub(in crate::run) struct Alone {
    _hold: library::Hold,
    _exit: Task<()>,
}

/// How a play with no trainer stands.
#[derive(Clone, Copy, PartialEq)]
pub enum Solo {
    Opening(Stage),
    Playing,
}

impl Runs {
    /// `game`'s play while no trainer is in it.
    pub fn solo(&self, game: &GameId) -> Option<Solo> {
        if let Some(opening) = self.opening.as_ref().filter(|opening| opening.game == *game) {
            return Some(Solo::Opening(opening.stage));
        }
        let playing = self.playing.as_ref().filter(|playing| playing.id == *game && self.slots.is_empty())?;
        playing.alone.as_ref().map(|_| Solo::Playing)
    }

    pub fn plays_alone(&self, game: &Game) -> bool {
        self.queued(game)
    }

    /// The files of an anti-cheat are in `game`'s folder, and the person has not said to go on.
    pub fn at_risk(&self, game: &GameId, cx: &App) -> bool {
        let listed = self.library.read(cx).game(game);
        let guarded = listed.and_then(|listed| listed.install_in_use()).is_some_and(|install| !install.anti_cheat.is_empty());
        guarded && !self.trainers.read(cx).game_profile(game).at_own_risk
    }

    /// Nothing for a game `at_risk`: `Ask` asks first.
    pub fn play_alone(&mut self, game: &GameId, cx: &mut Context<Self>) {
        if self.at_risk(game, cx) {
            return;
        }
        let listed = self.library.read(cx).game(game).filter(|listed| self.plays_alone(listed));
        let Some(site) = listed.and_then(|listed| listed.site()) else { return };
        // Picked in the game list: STOP is on its page.
        if self.library.read(cx).open_id() != Some(game) {
            self.library.update(cx, |library, cx| library.open(game.clone(), cx));
        }
        if self.hand_over(game, &site, Intent::Alone, cx) {
            return;
        }
        let site = Site { under_way: self.hosted.contains(game), ..site };
        let launch = if self.apart(game) { Launch::User } else { Launch::Start };
        self.resume = None;
        self.starts += 1;
        self.failures.clear();
        let task = cx.spawn(async move |runs, cx| {
            let (progress, mut progress_cx) = (runs.clone(), cx.clone());
            let stage = move |stage| {
                progress.update(&mut progress_cx, |runs, cx| runs.opening_at(stage, cx)).ok();
            };
            let outcome = run::play(site, launch, stage).await;
            runs.update(cx, |runs, cx| runs.opened(outcome, cx)).ok();
        });
        let hold = self.holds.hold_game(game.clone());
        self.opening = Some(Opening { game: game.clone(), stage: Stage::WaitingForGame, hold, _task: task });
        self.changed(RunEvent::Starting, cx);
    }

    fn opening_at(&mut self, stage: Stage, cx: &mut Context<Self>) {
        if let Some(opening) = &mut self.opening {
            opening.stage = stage;
            self.programs.open = None;
            cx.notify();
        }
    }

    fn opened(&mut self, outcome: Result<GameSession, Failure>, cx: &mut Context<Self>) {
        let Some(Opening { game, hold, .. }) = self.opening.take() else { return };
        let session = match outcome {
            Ok(session) if session.has_exited() => Err(Failure::new(FailureKind::GameExited)),
            outcome => outcome,
        };
        match session {
            Ok(session) => {
                log::info!("{game} is played with no trainer");
                let exited = session.exited();
                let exit = cx.spawn(async move |runs, cx| {
                    exited.await;
                    runs.update(cx, |runs, cx| {
                        runs.departed(cx);
                        runs.changed(RunEvent::Ended, cx);
                    })
                    .ok();
                });
                self.enter(game, session, None, Some(Alone { _hold: hold, _exit: exit }), cx);
                cx.emit(GameEvent::Live);
                self.changed(RunEvent::Live, cx);
            }
            Err(error) => {
                log::warn!("{game} is not played: {error}");
                self.failures.push(Failed { game, trainer: None, error, may_remain: false });
                self.changed(RunEvent::Failed, cx);
            }
        }
    }
}
