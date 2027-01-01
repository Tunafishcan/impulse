//! An import starts only after the added game appears in the library.

use gpui_kit::{App, Context, Div, Entity, IntoElement, Render, SharedString, Window, component::v_flex, prelude::*};
use i18n::Arg;
use model::{Ref, SourceId};
use tweak_ui::{
    Role, tokens,
    widgets::{DialogHandle, Press, RadioLook, Size, Variant, button, icon, radio_group},
};

use super::GamePicker;
use crate::{
    library::{Found, Library, import},
    ui::{
        assets::Icon,
        dialog::{Kept, group, message, row, titled},
        key,
        text::{t, text as said, tf},
    },
};

#[derive(Clone, Debug, PartialEq)]
enum Pick {
    Match(usize),
    Find,
    Import(SourceId),
    None,
}

struct Adding {
    picker: Entity<GamePicker>,
    dialog: Option<DialogHandle>,
    found: Found,
    picks: Vec<Pick>,
    labels: Vec<SharedString>,
    hints: Vec<SharedString>,
    picked: usize,
    path: SharedString,
    named: Option<SharedString>,
}

impl Adding {
    fn new(found: Found, picks: Vec<Pick>, picker: Entity<GamePicker>, library: &Library, cx: &App) -> Self {
        let (labels, hints) = picks.iter().map(|pick| words(pick, &found, library, cx)).unzip();
        let named = match found.owners.first() {
            Some(&at) => Some(tf(cx, key::ADD_NAMED_CATALOG, &[("name", Arg::Str(&found.games[at].name))])),
            None if found.named.is_empty() => None,
            None => Some(tf(cx, key::ADD_NAMED_FOLDER, &[("name", Arg::Str(&found.named))])),
        };
        let path = found.exe.display().to_string().into();
        Self { picker, dialog: None, found, picks, labels, hints, picked: 0, path, named }
    }
}

impl GamePicker {
    pub(super) fn offer(&mut self, mut found: Found, selected: Option<Ref>, window: &mut Window, cx: &mut Context<Self>) {
        if !self.library.read(cx).current_lookup(&found) {
            let card = self.dialog.clone().filter(|card| card.is_open(cx));
            return self.look_up(found.exe, card, selected, window, cx);
        }
        let chosen = selected.is_some();
        if let Some(id) = selected {
            found.owners.retain(|&at| found.games[at].id == id);
            if found.owners.is_empty() {
                return self.dismiss(window, cx);
            }
        }
        if !chosen && let Some(added) = self.library.read(cx).added(&found.exe, &found.games, &found.owners) {
            self.dialog.close(window, cx);
            return self.library.update(cx, |library, cx| library.reopen(added, found.exe, None, cx));
        }
        if found.owners.len() > 1 {
            return self.which(found, window, cx);
        }
        let imports = self.library.read(cx).import_kinds().iter().map(|(source, _)| source);
        let picks = picks(&found.owners, !found.games.is_empty(), imports);
        if let [pick] = &picks[..] {
            self.dialog.close(window, cx);
            return self.go(&found, pick, window, cx);
        }
        let adding = Adding::new(found, picks, cx.entity(), self.library.read(cx), cx);
        let view = cx.new(|_| adding);
        let confirm = view.clone();
        let dialog = titled(key::PICKER_TITLE, None, view.clone(), cx)
            .on_confirm(move |_, window, cx| confirm.update(cx, |view, cx| view.confirm(window, cx)));
        self.open(dialog, window, cx);
        view.update(cx, |view, _| view.dialog = self.dialog.clone());
    }

    fn go(&mut self, found: &Found, pick: &Pick, window: &mut Window, cx: &mut Context<Self>) {
        let exe = found.exe.clone();
        let at = match pick {
            Pick::Find => return self.by_name(exe, window, cx),
            Pick::Match(at) => Some(*at),
            Pick::Import(_) => found.owners.first().copied(),
            Pick::None => None,
        };
        let record = at.map(|at| &found.games[at].id);
        let added = self.library.update(cx, |library, cx| library.add(exe, record, cx));
        let Pick::Import(source) = pick else { return added.detach() };
        let (library, source) = (self.library.clone(), source.clone());
        cx.spawn(async move |_, cx| {
            let Some(id) = added.await else { return };
            cx.update(|cx| import(&library, Some(id), source, None, cx));
        })
        .detach();
    }
}

impl Adding {
    fn confirm(&self, window: &mut Window, cx: &mut Context<Self>) {
        if self.dialog.is_open(cx) {
            self.picker.update(cx, |picker, cx| {
                picker.dialog.close(window, cx);
                picker.go(&self.found, &self.picks[self.picked], window, cx);
            });
        }
    }
}

impl Render for Adding {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tk = tokens(cx);
        let named = self.named.clone().filter(|_| !matches!(self.picks[self.picked], Pick::Find));
        let change = button("add-change", t(cx, key::ADD_CHANGE), Variant::Outline, Role::Neutral, Size::Sm, cx).on_press(cx.listener(
            |view, _, window, cx| {
                let card = view.dialog.clone();
                view.picker.update(cx, |picker, cx| {
                    picker.ask_exe(window, cx, move |picker, exe, window, cx| picker.look_up(exe, card, None, window, cx));
                });
            },
        ));
        let lead = icon(Icon::File.path(), 14., tk.color.text_3).into_any_element();
        let program = row(lead, self.path.clone(), named, None, cx).child(change);
        let view = cx.weak_entity();
        let trainers = radio_group("add-trainer", t(cx, key::ADD_TRAINER), self.labels.clone(), self.picked, move |at, _, cx| {
            view.update(cx, |view, cx| {
                view.picked = at;
                cx.notify();
            })
            .ok();
        })
        .look(RadioLook::Rows)
        .hints(self.hints.clone());
        let body = v_flex()
            .gap(tk.u(4.))
            .child(group(t(cx, key::ADD_PROGRAM), [program], cx))
            .child(group(t(cx, key::ADD_TRAINER), None::<Div>, cx).child(trainers));
        let buttons = [
            button("add-cancel", t(cx, key::CANCEL), Variant::Outline, Role::Neutral, Size::Md, cx)
                .on_press(cx.listener(|view, _, window, cx| view.dialog.close(window, cx))),
            button("add-yes", t(cx, key::ADD_YES), Variant::Solid, Role::Accent, Size::Md, cx)
                .on_press(cx.listener(|view, _, window, cx| view.confirm(window, cx))),
        ];
        message(body, buttons, cx)
    }
}

fn picks<'a>(owners: &[usize], catalog: bool, imports: impl Iterator<Item = &'a SourceId>) -> Vec<Pick> {
    let mut picks = Vec::new();
    match owners.first() {
        Some(&at) => picks.push(Pick::Match(at)),
        None if catalog => picks.push(Pick::Find),
        None => {}
    }
    picks.extend(imports.cloned().map(Pick::Import));
    if owners.is_empty() {
        picks.push(Pick::None);
    }
    picks
}

fn words(pick: &Pick, found: &Found, library: &Library, cx: &App) -> (SharedString, SharedString) {
    match pick {
        Pick::Match(at) => {
            let record = &found.games[*at];
            let listed = library.row_of(&record.id).is_some().then(|| t(cx, key::ADD_IN_LIBRARY));
            let Some(offer) = &record.trainer else {
                return (record.name.clone().into(), meta([t(cx, key::ADD_MATCH), t(cx, key::ADD_NO_TRAINER)].into_iter().chain(listed)));
            };
            let engine = library.engines(cx).list().iter().find(|(engine, _)| engine.id == offer.engine);
            let name = match engine {
                Some((engine, _)) => {
                    tf(cx, key::ADD_MATCH_NAME, &[("engine", Arg::Str(&said(cx, &engine.name))), ("name", Arg::Str(&record.name))])
                }
                None => record.name.clone().into(),
            };
            let mods = tf(cx, key::TRAINER_MODS, &[("count", Arg::Num(offer.cheats.into()))]);
            (name, meta([t(cx, key::ADD_MATCH), mods].into_iter().chain(listed)))
        }
        Pick::Find => (t(cx, key::ADD_FIND), t(cx, key::ADD_FIND_HINT)),
        Pick::Import(source) => {
            let kind = library.import_kinds().iter().find(|(kind, _)| kind == source).map(|(_, kind)| kind);
            let name = kind.map(|kind| said(cx, &kind.name)).unwrap_or_default();
            let files =
                kind.map(|kind| kind.extensions.iter().map(|extension| format!(".{}", extension.to_uppercase())).collect::<Vec<_>>());
            let label = tf(cx, key::LIBRARY_SOURCE_IMPORT, &[("name", Arg::Str(&name))]);
            (label, tf(cx, key::ADD_IMPORT_HINT, &[("files", Arg::Str(&files.unwrap_or_default().join(" ")))]))
        }
        Pick::None => (t(cx, key::ADD_NONE), t(cx, key::ADD_NONE_HINT)),
    }
}

fn meta(parts: impl Iterator<Item = SharedString>) -> SharedString {
    parts.collect::<Vec<_>>().join(" · ").into()
}

#[cfg(test)]
mod tests {
    use model::SourceId;

    use super::{Pick, picks};

    #[test]
    fn a_lone_match_is_the_only_row_until_a_file_can_be_imported() {
        let tables = SourceId::new("tables").unwrap();
        assert_eq!(picks(&[4], true, [].iter()), [Pick::Match(4)]);
        assert_eq!(picks(&[4], true, [&tables].into_iter()), [Pick::Match(4), Pick::Import(tables.clone())]);
    }

    #[test]
    fn without_a_match_the_catalog_by_name_and_none_frame_the_imports() {
        let tables = SourceId::new("tables").unwrap();
        assert_eq!(picks(&[], true, [&tables].into_iter()), [Pick::Find, Pick::Import(tables.clone()), Pick::None]);
        assert_eq!(picks(&[], false, [&tables].into_iter()), [Pick::Import(tables), Pick::None]);
        assert_eq!(picks(&[], false, [].iter()), [Pick::None], "no catalog, nothing to import: its own game at once");
    }
}
