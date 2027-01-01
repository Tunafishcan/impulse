//! Catalog choices by name, executable owner or trainer.

use std::path::PathBuf;

use client::library::{GameId, by_name, release_of};
use gpui_kit::{Context, Entity, IntoElement, Render, SharedString, Window, prelude::*};
use i18n::{Arg, Key};
use model::Ref;
use tweak_ui::{
    Role, Text, tokens,
    widgets::{DialogHandle, Press, badge, clipped},
};

use super::GamePicker;
use crate::{
    library::Found,
    ui::{
        choices::{Filter, SHOWN, area, body, choice, grouped, tags},
        dialog::{Kept, listed},
        key,
        text::{t, tf},
    },
};

enum Purpose {
    Which(Found),
    Add {
        exe: PathBuf,
    },
    /// `current`: the record whose trainer the game uses now.
    Trainer {
        game: GameId,
        current: Option<Ref>,
    },
}

impl Purpose {
    fn words(&self) -> (Key, Key) {
        match self {
            Purpose::Which(_) => (key::PICKER_TITLE, key::PICKER_OWNED),
            Purpose::Add { .. } => (key::PICKER_TITLE, key::PICKER_UNOWNED),
            Purpose::Trainer { .. } => (key::PICKER_TRAINER_TITLE, key::PICKER_TRAINER),
        }
    }
}

struct Choice {
    id: Ref,
    cheats: Option<u32>,
    name: SharedString,
    search: String,
    store: SharedString,
}

impl Choice {
    fn of(record: &model::Game) -> Self {
        Self {
            id: record.id.clone(),
            cheats: record.trainer.as_ref().map(|offer| offer.cheats),
            name: record.name.clone().into(),
            search: record.name.to_lowercase(),
            store: release_of(record).into(),
        }
    }
}

struct List {
    picker: Entity<GamePicker>,
    dialog: Option<DialogHandle>,
    purpose: Purpose,
    choices: Vec<Choice>,
    subject: SharedString,
    filter: Filter,
}

impl GamePicker {
    pub fn trainer(&mut self, id: &GameId, window: &mut Window, cx: &mut Context<Self>) {
        let library = self.library.read(cx);
        let (Some(list), Some(game)) = (library.list(), library.game(id)) else { return };
        let choices = list.trainer_records(game).into_iter().map(|at| Choice::of(&list.catalog[at])).collect();
        let subject = match &game.store {
            Some(store) => format!("{}  {store}", game.name),
            None => game.name.to_string(),
        };
        let purpose = Purpose::Trainer { game: id.clone(), current: game.trainer_link().cloned() };
        self.open_list(purpose, choices, subject.into(), window, cx);
    }

    pub(super) fn which(&mut self, found: Found, window: &mut Window, cx: &mut Context<Self>) {
        let mut choices: Vec<Choice> = found.owners.iter().map(|&at| Choice::of(&found.games[at])).collect();
        choices.sort_by(|a, b| by_name(&a.search, &b.search));
        let subject = found.exe.display().to_string().into();
        self.open_list(Purpose::Which(found), choices, subject, window, cx);
    }

    pub(super) fn by_name(&mut self, exe: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        let mut choices: Vec<_> = self.library.read(cx).trainer_records().map(Choice::of).collect();
        choices.sort_by(|a, b| by_name(&a.search, &b.search));
        let subject = exe.display().to_string().into();
        self.open_list(Purpose::Add { exe }, choices, subject, window, cx);
    }

    fn open_list(&mut self, purpose: Purpose, choices: Vec<Choice>, subject: SharedString, window: &mut Window, cx: &mut Context<Self>) {
        let (picker, title) = (cx.entity(), purpose.words().0);
        let view = cx.new(|cx| {
            let filter = Filter::new(key::PICKER_FILTER, List::filter_mut, List::refilter, List::choose, window, cx);
            List { picker, dialog: None, purpose, choices, subject, filter }
        });
        self.open(listed(title, 520., view.clone(), cx), window, cx);
        view.update(cx, |list, cx| {
            list.dialog = self.dialog.clone();
            list.filter.focus(window, cx);
            list.refilter(cx);
        });
    }
}

impl List {
    fn filter_mut(&mut self) -> Option<&mut Filter> {
        Some(&mut self.filter)
    }

    fn refilter(&mut self, cx: &mut Context<Self>) {
        let query = self.filter.query(cx);
        let rows = match &self.purpose {
            Purpose::Add { .. } if query.is_empty() => Vec::new(),
            _ => (0..self.choices.len()).filter(|&at| self.choices[at].search.contains(&query)).take(SHOWN).collect(),
        };
        self.filter.show(rows);
        cx.notify();
    }

    fn choose(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if !self.dialog.is_open(cx) {
            return;
        }
        let id = &self.choices[index].id;
        self.picker.update(cx, |picker, cx| {
            match &self.purpose {
                Purpose::Which(found) => return picker.offer(found.clone(), Some(id.clone()), window, cx),
                Purpose::Add { exe } => picker.library.update(cx, |library, cx| library.add_as(exe.clone(), id, cx)),
                Purpose::Trainer { game, .. } => {
                    picker.library.update(cx, |library, cx| library.set_trainer(game, Some(id), cx));
                }
            }
            picker.dismiss(window, cx);
        });
    }
}

impl Render for List {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tk = tokens(cx);
        let library = self.picker.read(cx).library.read(cx);
        let rows: Vec<_> = self
            .filter
            .shown
            .iter()
            .enumerate()
            .map(|(row, &index)| {
                let pick = &self.choices[index];
                let in_library = || tf(cx, key::PICKER_IN_LIBRARY, &[("store", Arg::Str(&pick.store))]);
                let (tag, mods, in_use) = match &self.purpose {
                    Purpose::Which(_) | Purpose::Add { .. } if library.row_of(&pick.id).is_some() => (in_library(), None, false),
                    Purpose::Which(_) | Purpose::Add { .. } => (pick.store.clone(), None, false),
                    Purpose::Trainer { current, .. } => {
                        let mods = pick.cheats.map(|count| tf(cx, key::TRAINER_MODS, &[("count", Arg::Num(count.into()))]));
                        (pick.store.clone(), mods, current.as_ref() == Some(&pick.id))
                    }
                };
                let trailing = tags(mods, tag, cx).when(in_use, |tags| tags.child(badge(t(cx, key::PICKER_IN_USE), Role::Accent)));
                choice(("choice", index), pick.name.clone(), None, row == self.filter.selected, cx)
                    .on_activate(cx.listener(move |view, _, window, cx| view.choose(index, window, cx)))
                    .child(trailing)
            })
            .collect();
        let (title, caption) = self.purpose.words();
        let title = t(cx, title);
        let field = self.filter.driving(title.clone(), Vec::new(), Self::filter_mut, cx);
        let (scroll, selected) = (&self.filter.scroll, self.filter.selected);
        let choices = grouped(area("choices", scroll), title, rows, &[], selected, cx);
        let none = self.filter.shown.is_empty() && !self.filter.query(cx).is_empty();
        let subject = clipped("picker-subject", Text::Code, self.subject.clone()).text_color(tk.color.text_3).min_w_0();
        body(Some(subject.into_any_element()), caption, field, choices, scroll, none, cx)
    }
}
