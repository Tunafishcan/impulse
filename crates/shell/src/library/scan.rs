//! Listing the games: with each copy of the catalog, or without one.

use std::{sync::Arc, time::Instant};

use blocking::unblock;
use client::{Registry, library as listing};
use futures::StreamExt;
use gpui_kit::{Context, Task};
use model::Snapshot;

use super::{Library, LibraryEvent, OwnersChanged, RowsChanged, rows_changed};

impl Library {
    /// The latest picks, selection and open game may differ from those the scan started with.
    pub(super) fn set(&mut self, mut list: listing::Library, cx: &mut Context<Self>) {
        let was = self.open_id().cloned();
        let scanned = self.scanned;
        if scanned {
            list.migrate(&mut self.picked, &mut self.links, &mut self.selections);
        }
        let moved_to = |id: &listing::GameId| list.moved_to(id).filter(|_| scanned).cloned();
        // The one kept, not the one open: a list without its row (no catalog yet) may have opened the first meanwhile.
        let saved = self.settings.read(cx).prefs().game.clone();
        if let Some(row) = saved.as_ref().and_then(moved_to) {
            self.keep_open(row, cx);
        } else if let Some(id) = saved.filter(|id| list.game(id).is_some()) {
            self.open = Some(id);
        }
        // An away favorite shows under its install's id: the install now elsewhere lists it.
        if let Some(row) = self.shown_as.as_ref().and_then(moved_to) {
            self.shown_as = Some(row);
        }
        let on = self.on(cx);
        list.select(&mut self.selections, &self.imports, &on);
        // The browse under way, else the game shown.
        let browsed = self.wanted.clone().or_else(|| Some((self.browsed.as_ref()?.record_id()?.clone(), false)));
        let landing = list.land(self.list.as_ref(), self.open.as_ref(), browsed, self.shown_as.as_ref());
        let replaced = self.list.as_ref().is_none_or(|old| !Arc::ptr_eq(&old.catalog, &list.catalog));
        self.list = Some(list);
        if replaced {
            self.retry_picks(cx);
        }
        let listed = match landing {
            listing::Landing::Listed(id) => {
                self.stop_browsing();
                self.keep_open(id, cx);
                true
            }
            listing::Landing::Kept { open, browse } => {
                self.open = open;
                if let Some((record, opens)) = browse {
                    self.load_browsed(record, opens, cx);
                }
                false
            }
        };
        if listed || self.open_id() != was.as_ref() {
            cx.emit(LibraryEvent::Opened);
        }
        cx.emit(LibraryEvent::Listed);
        if self.catalog_ready {
            cx.emit(OwnersChanged);
        }
        rows_changed(cx);
    }

    pub(super) fn rescan(&mut self, cx: &mut Context<Self>) {
        self.scan(false, cx);
    }

    /// The scan owns the migration baseline until its replacement is on disk.
    pub(super) fn scan(&mut self, only_changed: bool, cx: &mut Context<Self>) {
        self.looked = None;
        if self.scanning {
            return;
        }
        self.scanning = true;
        let version = self.picked.version();
        let (games, picked, paths) = (self.catalog.clone(), self.picked.snapshot(), self.paths.clone());
        let first = self.list.is_none();
        cx.spawn(async move |library, cx| {
            let current = |library: &mut Library, version: u64, cx: &mut Context<Library>| {
                if Arc::ptr_eq(&games, &library.catalog) && library.picked.version() == version {
                    return true;
                }
                library.scanning = false;
                library.rescan(cx);
                false
            };
            if first {
                let (all, copy, paths) = (games.clone(), picked.clone(), paths.clone());
                let kept = unblock(move || listing::kept(&all, &copy, &paths)).await;
                let proceed = library.update(cx, |library, cx| {
                    if !current(library, version, cx) {
                        return false;
                    }
                    if let Some(list) = kept {
                        library.set(list, cx);
                    }
                    true
                });
                if !matches!(proceed, Ok(true)) {
                    return;
                }
            }
            let (all, scan_paths) = (games.clone(), paths.clone());
            let scanned = unblock(move || listing::scan(&all, &picked, &scan_paths, only_changed)).await;
            let accepted = library.update(cx, |library, cx| {
                if !current(library, version, cx) {
                    return None;
                }
                let installs = scanned.and_then(|(list, installs)| {
                    library.scanned = true;
                    library.set(list, cx);
                    library.landed(cx);
                    installs
                });
                // Migration can move a picked install while the list lands.
                Some((installs, library.picked.version()))
            });
            let Ok(Some((installs, version))) = accepted else { return };
            if let Some(installs) = installs {
                unblock(move || installs.keep(&paths)).await;
            }
            library
                .update(cx, |library, cx| {
                    if current(library, version, cx) {
                        library.scanning = false;
                        library.looked = Some(Instant::now());
                    }
                })
                .ok();
        })
        .detach();
    }

    fn wake_pickers(&mut self) {
        for waiting in self.waiting.drain(..) {
            waiting.send(self.catalog.clone()).ok();
        }
    }

    fn replace_catalog(&mut self, games: Vec<model::Game>, cx: &mut Context<Self>) {
        self.catalog = Arc::new(games);
        self.wake_pickers();
        self.rescan(cx);
    }
}

/// The launchers can list games before a catalog arrives. A failed refresh never empties a copy.
pub(super) fn listen(registry: &Arc<Registry>, cx: &mut Context<Library>) -> Task<()> {
    let mut games = registry.games();
    cx.spawn(async move |library, cx| {
        let mut started = false;
        let mut have_copy = false;
        while let Some(snapshot) = games.next().await {
            let (all, failure) = match snapshot {
                Snapshot::Cached(Some(all)) | Snapshot::Fresh(Ok(all)) => (Some(all), None),
                Snapshot::Fresh(Err(e)) if !have_copy => (None, Some(e)),
                Snapshot::Cached(None) => (None, None),
                Snapshot::Fresh(Err(_)) => continue,
            };
            have_copy |= all.is_some();
            library
                .update(cx, |library, cx| {
                    let was = library.no_catalog();
                    library.catalog_failure = failure;
                    if was != library.no_catalog() {
                        cx.emit(RowsChanged);
                    }
                    if let Some(all) = all {
                        library.scanned = false;
                        library.replace_catalog(all, cx);
                    } else if !started {
                        library.rescan(cx);
                    }
                    cx.notify();
                })
                .ok();
            started = true;
        }
        library
            .update(cx, |library, cx| {
                library.catalog_ready = true;
                library.wake_pickers();
                if library.scanned {
                    cx.emit(OwnersChanged);
                }
            })
            .ok();
    })
}

pub(super) fn refresh(registry: &Arc<Registry>, cx: &mut Context<Library>) -> Task<()> {
    let mut games = registry.games();
    cx.spawn(async move |library, cx| {
        while let Some(snapshot) = games.next().await {
            if let Snapshot::Fresh(Ok(all)) = snapshot {
                library.update(cx, |library, cx| library.replace_catalog(all, cx)).ok();
            }
        }
    })
}
