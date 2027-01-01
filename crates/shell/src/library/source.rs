//! Which install and edition a game uses, and the executable the user gives it.

use std::{
    iter, mem,
    path::{Path, PathBuf},
    sync::Arc,
};

use blocking::unblock;
use client::library::{Forgotten, Game, GameId, sources};
use gpui_kit::{Context, Task};
use model::Ref;

use super::{Library, LibraryEvent, OwnersChanged};

pub(super) struct Picking {
    exe: PathBuf,
    record: Option<Ref>,
    _read: Option<Task<()>>,
}

impl Library {
    /// Uses the game's install in use, or its `other` one, as its `edition` (by file, where it has several), unless a
    /// run occupies the game.
    pub fn use_source(&mut self, id: &GameId, other: bool, edition: Option<&str>, cx: &mut Context<Self>) {
        if self.holds.holds(id) {
            return;
        }
        self.picking.remove(id);
        let Some(game) = self.game(id) else { return };
        let found = if other { &game.other } else { &game.install };
        // The row names the file that will start: a Change .exe by the user.
        if let Some((exe, record)) = found.as_ref().zip(edition).and_then(|(found, edition)| game.edition_exe(found, edition)) {
            return self.pick(id.clone(), exe, Some(&record), cx);
        }
        if !other && (edition.is_none() || self.selections.edition(id) == edition) {
            return;
        }
        let was = game.edition_used();
        if other && let Some(list) = &mut self.list {
            list.switch(id, &mut self.picked);
        }
        if let Some(edition) = edition {
            self.selections.use_edition(id, was.as_deref().unwrap_or(edition), edition);
        }
        self.switched(cx);
    }

    /// A launcher started the game by `exe`: the edition it runs is in use now. `false`: the user's own executable runs
    /// another.
    pub fn started_by(&mut self, id: &GameId, exe: &Path, cx: &mut Context<Self>) -> bool {
        let Some(game) = self.game(id) else { return true };
        let Some(edition) = game.edition_at(exe).filter(|edition| game.edition_used().as_ref() != Some(edition)) else { return true };
        if game.install.as_ref().is_some_and(|found| game.edition_exe(found, &edition).is_some()) {
            return false;
        }
        self.use_source(id, false, Some(&edition), cx);
        true
    }

    /// After a game's source changed: the edition in use there, with its trainers, is read anew.
    fn switched(&mut self, cx: &mut Context<Self>) {
        self.relink(cx);
        cx.emit(OwnersChanged);
        cx.emit(LibraryEvent::Switched);
    }

    /// The program the game's trainers attach to, by its file name; `None`: the one each trainer names.
    pub fn set_process(&mut self, id: &GameId, process: Option<&str>, cx: &mut Context<Self>) {
        let Some(game) = self.game(id).filter(|_| !self.holds.holds(id)) else { return };
        self.selections.set_process(id, game.edition().as_deref(), process);
        self.relink(cx);
        cx.emit(LibraryEvent::Switched);
    }

    /// Pending reads belong to the catalog that resolves their editions. A replacement retries the latest pick per game.
    pub(super) fn retry_picks(&mut self, cx: &mut Context<Self>) {
        for (id, pick) in mem::take(&mut self.picking) {
            self.pick(id, pick.exe, pick.record.as_ref(), cx);
        }
    }

    pub fn pick(&mut self, id: GameId, exe: PathBuf, record: Option<&Ref>, cx: &mut Context<Self>) {
        let Some(game) = self.game(&id).filter(|_| !self.holds.holds(&id)) else { return };
        let record = record.or_else(|| game.record_id()).cloned();
        let catalog = self.catalog.clone();
        let current = self.list.as_ref().is_some_and(|list| Arc::ptr_eq(&list.catalog, &catalog));
        let read = current.then(|| {
            let (id, record, exe) = (id.clone(), record.clone(), exe.clone());
            cx.spawn(async move |library, cx| {
                let install = unblock(move || {
                    let source = match record {
                        Some(id) => Some(catalog.iter().find(|game| game.id == id)?),
                        None => None,
                    };
                    sources::pick(source, &catalog, &exe)
                })
                .await;
                library
                    .update(cx, |library, cx| {
                        let Some(list) = library.list.as_mut().filter(|list| Arc::ptr_eq(&list.catalog, &library.catalog)) else { return };
                        library.picking.remove(&id);
                        let Some(install) = install.filter(|_| !library.holds.holds(&id)) else { return };
                        list.pick(&id, install, &mut library.picked, &mut library.selections);
                        library.switched(cx);
                    })
                    .ok();
            })
        });
        self.picking.insert(id, Picking { exe, record, _read: read });
    }

    /// The listed game `exe`, maybe one of `games[at]`, was added as before, or another edition in its folder was. One
    /// kept as the wrong game is none of them: it is added anew.
    pub fn added(&self, exe: &Path, games: &[model::Game], at: &[usize]) -> Option<GameId> {
        let ids = iter::once(GameId::exe(exe)).chain(at.iter().map(|&at| sources::added(games, at, exe).0));
        let owners: Vec<_> = at.iter().map(|&at| &games[at]).collect();
        let list = self.list.as_ref()?;
        ids.into_iter().find(|id| list.game(id).is_some() && !list.mistaken(id, exe, &owners))
    }

    /// Whether the listed game `id` is of `record`'s title, or runs: then it stays what it is.
    pub(super) fn lists(&self, id: &GameId, record: &model::Game) -> bool {
        self.list.as_ref().is_some_and(|list| list.lists(id, record)) || self.game(id).is_some() && self.holds.holds(id)
    }

    /// Opens a listed game with `exe` as its source. One added from it before keeps the executable it has since, but for
    /// another edition of the same install.
    pub fn reopen(&mut self, id: GameId, exe: PathBuf, record: Option<&Ref>, cx: &mut Context<Self>) {
        let kept = |game: &Arc<Game>| game.edition_at(&exe).is_none_or(|edition| game.edition_used() == Some(edition));
        if id != GameId::exe(&exe) || !self.game(&id).is_some_and(kept) {
            self.pick(id.clone(), exe, record, cx);
        }
        self.open(id, cx);
    }

    /// Forgets the game's picked executable; a game the user added leaves the list with it. A run occupying it keeps it.
    pub fn forget(&mut self, id: &GameId, cx: &mut Context<Self>) {
        if self.holds.holds(id) {
            return;
        }
        self.picking.remove(id);
        let Some(list) = &mut self.list else {
            self.picked.forget(id);
            return;
        };
        match list.forget(id, &mut self.picked) {
            Forgotten::Missing => {}
            Forgotten::Switched => self.switched(cx),
            Forgotten::Removed(without) => self.set(without, cx),
        }
    }
}
