//! A game the user starts, for a trainer that attaches only then: whether its program runs (Attach waits for it,
//! followed while no run is active) and Start game.

use blocking::unblock;
use client::{library::GameId, run};
use futures::StreamExt;
use gpui_kit::{App, Context, Task};
use model::{Launch, Process, Rule};

use crate::run::{Failed, RunEvent, Runs};

pub(in crate::run) struct Seen {
    game: GameId,
    /// What the watch follows: the trainer's target in the install in use.
    rule: Rule,
    program: Presence,
    _watch: Task<()>,
}

/// Whether the program a trainer waits for runs.
#[derive(PartialEq)]
pub(in crate::run) enum Presence {
    Running(Process),
    Absent,
    /// Nothing watches for it, or the watch failed and is not tried again for this rule: Attach finds out on press.
    Unknown,
}

impl Runs {
    /// `game`'s program while a trainer waits for the user to start it.
    pub(in crate::run) fn seen(&self, game: &GameId) -> &Presence {
        self.seen.as_ref().filter(|seen| seen.game == *game).map_or(&Presence::Unknown, |seen| &seen.program)
    }

    /// `game`'s trainer attaches only to a game the user started: Attach, with Start game beside it where it can be.
    pub fn user_starts(&self, game: &GameId, cx: &App) -> bool {
        self.trainers.read(cx).sheet(game).is_some_and(|sheet| self.starter(game, sheet) == Launch::User)
    }

    /// Follows the open game while its trainer attaches only to a game the user started and no run is active.
    pub(in crate::run) fn follow_seen(&mut self, cx: &mut Context<Self>) {
        let (library, trainers) = (self.library.read(cx), self.trainers.read(cx));
        let wanted = library.opened().filter(|_| !self.is_active()).and_then(|game| {
            let sheet = trainers.sheet(&game.id).filter(|sheet| self.starter(&game.id, sheet) == Launch::User)?;
            Some((game.id.clone(), run::rule(&sheet.plan.target, &game.target()?)))
        });
        if self.seen.as_ref().map(|seen| (&seen.game, &seen.rule)) == wanted.as_ref().map(|(game, rule)| (game, rule)) {
            return;
        }
        self.seen = wanted.map(|(game, rule)| {
            let (program, watch) = match run::seen(rule.clone()) {
                Ok(mut changes) => (
                    Presence::Absent,
                    cx.spawn(async move |runs, cx| {
                        while let Some(process) = changes.next().await {
                            let program = process.map_or(Presence::Absent, Presence::Running);
                            runs.update(cx, |runs, cx| runs.saw(program, cx)).ok();
                        }
                        // The watch's thread logged why it stopped.
                        runs.update(cx, |runs, cx| runs.saw(Presence::Unknown, cx)).ok();
                    }),
                ),
                Err(e) => {
                    log::warn!("cannot watch for {game}'s program: {e}");
                    (Presence::Unknown, Task::ready(()))
                }
            };
            Seen { game, rule, program, _watch: watch }
        });
        cx.emit(RunEvent::Seen);
        cx.notify();
    }

    fn saw(&mut self, program: Presence, cx: &mut Context<Self>) {
        let Some(seen) = self.seen.as_mut().filter(|seen| seen.program != program) else { return };
        seen.program = program;
        cx.emit(RunEvent::Seen);
        cx.notify();
        // A run resumed after a restart as administrator waits for the game to be seen too.
        self.resume_start(cx);
    }

    /// Start game: the game alone through its launcher, as the user would start it. A failure shows as the run's line
    /// unless a run came since; an older one goes as the user tries again. Never offered where
    /// `outside` starts the games: `starter` has any trainer attach there.
    pub fn start_game(&mut self, game: GameId, cx: &mut Context<Self>) {
        let Some(listed) = self.library.read(cx).game(&game).filter(|listed| self.starts(listed)) else {
            return;
        };
        let Some(site) = listed.target() else { return };
        let trainer = listed.stamp.trainer.clone();
        self.failures.clear();
        self.starts += 1;
        cx.notify();
        let starts = self.starts;
        cx.spawn(async move |runs, cx| {
            if let Err(e) = unblock(move || run::start_game(&site)).await {
                runs.update(cx, |runs, cx| {
                    if runs.starts == starts && !runs.is_active() {
                        runs.failures.push(Failed { game, trainer, error: e, may_remain: false });
                        runs.changed(RunEvent::Failed, cx);
                    }
                })
                .ok();
            }
        })
        .detach();
    }
}
