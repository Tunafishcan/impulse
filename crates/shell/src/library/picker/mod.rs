//! A picker owns pending file requests. Each dialog owns its rows through the exit animation.

mod add;
mod list;

use std::path::PathBuf;

use gpui_kit::{App, Context, Entity, Window};
use model::Ref;
use tweak_ui::widgets::{Dialog, DialogHandle};

use super::Library;
use crate::ui::{
    dialog::{Kept, show},
    input::{Pick, ask_paths},
    key,
};

pub struct GamePicker {
    library: Entity<Library>,
    dialog: Option<DialogHandle>,
    /// Dismissal invalidates outstanding file prompts and lookups.
    asked: u64,
}

impl GamePicker {
    pub fn new(library: Entity<Library>) -> Self {
        Self { library, dialog: None, asked: 0 }
    }

    pub fn is_open(&self, cx: &App) -> bool {
        self.dialog.is_open(cx)
    }

    pub fn add(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.ask_exe(window, cx, |view, exe, window, cx| view.look_up(exe, None, None, window, cx));
    }

    fn ask_exe(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        then: impl FnOnce(&mut Self, PathBuf, &mut Window, &mut Context<Self>) + 'static,
    ) {
        let (exe, asked) = (pick_exe(cx), self.asked);
        cx.spawn_in(window, async move |view, cx| {
            let Some(exe) = exe.await else { return };
            view.update_in(cx, |view, window, cx| {
                if view.asked == asked {
                    then(view, exe, window, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    pub fn add_exe(&mut self, exe: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        self.look_up(exe, None, None, window, cx);
    }

    fn look_up(&mut self, exe: PathBuf, card: Option<DialogHandle>, selected: Option<Ref>, window: &mut Window, cx: &mut Context<Self>) {
        let (found, asked) = (self.library.update(cx, |library, cx| library.find(exe, cx)), self.asked);
        cx.spawn_in(window, async move |view, cx| {
            let found = found.await;
            view.update_in(cx, |view, window, cx| {
                // A Change request belongs to the card that opened the file picker.
                let live = card.as_ref().is_none_or(|card| card.is_open(cx));
                if view.asked == asked && live {
                    view.offer(found, selected, window, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    pub fn add_to(&mut self, record: Ref, window: &mut Window, cx: &mut Context<Self>) {
        self.ask_exe(window, cx, move |view, exe, _, cx| view.library.update(cx, |library, cx| library.add_as(exe, &record, cx)));
    }

    pub fn dismiss(&mut self, window: &mut Window, cx: &mut App) {
        self.asked += 1;
        self.dialog.close(window, cx);
    }

    fn open(&mut self, dialog: Dialog, window: &mut Window, cx: &mut Context<Self>) {
        self.dialog.close(window, cx);
        let picker = cx.weak_entity();
        let dialog = dialog.on_close(move |_, cx| {
            // The overlay needs to restore focus after the last picker closes.
            picker.update(cx, |_, cx| cx.notify()).ok();
        });
        self.dialog = show(dialog, window, cx);
    }
}

/// The file picked, if it is an executable; a shortcut comes as its target.
pub(super) fn pick_exe(cx: &mut App) -> impl Future<Output = Option<PathBuf>> + use<> {
    let picked = ask_paths(Pick::File, key::PICKER_PROMPT, None, cx);
    async move {
        let exe = picked.await.pop()?;
        let is_exe = exe.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("exe"));
        if !is_exe {
            log::warn!("{} is not an .exe", exe.display());
        }
        is_exe.then_some(exe)
    }
}
