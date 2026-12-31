//! Putting a fetched release in place: at the quit, on a restart, or once Windows let it in.

use std::path::{Path, PathBuf};

use anyhow::Result;
use blocking::unblock;
use gpui_kit::{App, Context};
use i18n::Key;
use updater::{Release, Version};

use super::{Busy, Failed, Updates};
use crate::ui::key;

/// A fetched release: in `<exe>.new`, waiting for the swap, or `kept` for the user to let it in.
pub(super) struct Staged {
    pub(super) release: Release,
    pub(super) kept: Option<PathBuf>,
}

/// What the swap at quit needs. The quit hook holds it, not the entity: a window that closes may drop the entity
/// before the app quits.
#[derive(Default)]
pub(super) struct Plan {
    /// Where an update goes; `None` when Windows would not say.
    pub(super) exe: Option<PathBuf>,
    /// The version fetched beside the executable and still on offer.
    pub(super) ready: Option<Version>,
    /// RESTART NOW was pressed: the swap starts the new executable.
    pub(super) restarting: bool,
}

impl Updates {
    /// Why the update waits for the quit: a restart would cut a running trainer off, and under Wine leave an Impulse
    /// that `impulse-proton` did not start, so does not follow.
    fn held(&self, cx: &App) -> Option<Key> {
        match client::wine() {
            true => Some(key::UPDATE_AT_QUIT),
            false if !self.runs.read(cx).is_active() => None,
            false if self.asks_permission() => Some(key::STOP_FIRST),
            false => Some(key::UPDATE_BUSY),
        }
    }

    /// The fetched release installs only from a press, after Windows asked the user: a quit asks nothing.
    pub fn asks_permission(&self) -> bool {
        self.staged.as_ref().is_some_and(|staged| staged.kept.is_some())
    }

    /// What the user is to know before a restart: why it waits, or that Windows will ask them.
    pub fn caution(&self, cx: &App) -> Option<Key> {
        self.held(cx).or(self.asks_permission().then_some(key::UPDATE_ASK_PERMISSION))
    }

    pub fn can_restart(&self, cx: &App) -> bool {
        self.ready().is_some() && self.held(cx).is_none() && self.busy != Some(Busy::Installing)
    }

    pub fn restart(&mut self, cx: &mut Context<Self>) {
        if !self.can_restart(cx) {
            return;
        }
        let Some((exe, kept, sha256)) = self.permitted() else {
            self.plan.borrow_mut().restarting = true;
            return cx.quit();
        };
        self.busy = Some(Busy::Installing);
        self.task = cx.spawn(async move |updates, cx| {
            let target = exe.clone();
            let done = unblock(move || updater::install(&target, &kept, &sha256)).await;
            updates.update(cx, |updates, cx| updates.installed(&exe, done, cx)).ok();
        });
        cx.notify();
    }

    /// What `updater::install` takes, for a release that needs it.
    fn permitted(&self) -> Option<(PathBuf, PathBuf, String)> {
        let staged = self.staged.as_ref()?;
        Some((self.plan.borrow().exe.clone()?, staged.kept.clone()?, staged.release.sha256.clone()))
    }

    fn installed(&mut self, exe: &Path, done: Result<bool>, cx: &mut Context<Self>) {
        self.busy = None;
        match done {
            Ok(true) => {
                if let Some(staged) = self.staged.take() {
                    log::info!("updated to {}", staged.release.version);
                }
                // A phone may have started a trainer meanwhile: then the next start is the new one's.
                if self.held(cx).is_none() {
                    if let Err(e) = updater::restart(exe) {
                        log::warn!("{e:#}");
                    }
                    cx.quit();
                }
            }
            // Declined: it stays on offer.
            Ok(false) => {}
            Err(e) => {
                log::warn!("update not installed: {e:#}");
                (self.staged, self.failed) = (None, Some(Failed::Install));
            }
        }
        cx.notify();
    }

    /// Impulse leaves this PC: the quit puts no other executable in its place.
    pub fn stand_down(&mut self) {
        *self.plan.borrow_mut() = Plan::default();
    }

    /// Tells the quit hook what to swap in.
    pub(super) fn publish(&self) {
        let swaps = self.ready().filter(|_| !self.asks_permission());
        self.plan.borrow_mut().ready = swaps.map(|release| release.version.clone());
    }
}

/// On quit: the fetched release takes the executable's place, and a restart starts it.
pub(super) fn apply(plan: &Plan) {
    let (Some(exe), Some(version)) = (plan.exe.as_deref(), &plan.ready) else { return };
    if let Err(e) = updater::swap(exe) {
        return log::warn!("update not installed: {e:#}");
    }
    log::info!("updated to {version}");
    if plan.restarting
        && let Err(e) = updater::restart(exe)
    {
        log::warn!("{e:#}");
    }
}
