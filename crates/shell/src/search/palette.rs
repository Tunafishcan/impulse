//! The search's dialog: its field, the providers' groups before anything is typed, then their rows ranked as one.

use client::search::rank;
use gpui_kit::{App, Context, IntoElement, Render, SharedString, Window, prelude::*};
use tweak_ui::widgets::{DialogHandle, Press};

use super::{Item, Provider};
use crate::ui::{
    choices::{Filter, SHOWN, area, body, choice, grouped, tags},
    dialog::{Kept, listed, show},
    key,
    text::{Texts, t},
};

pub struct Search {
    providers: Vec<Box<dyn Provider>>,
    dialog: Option<DialogHandle>,
}

/// Each card owns its results until its exit ends, even if another opens first.
struct Open {
    dialog: Option<DialogHandle>,
    items: Vec<Item>,
    /// Before anything is typed: the groups' rows in order, by index into `items`, and each head at its first row.
    start: Vec<usize>,
    heads: Vec<(usize, SharedString)>,
    filter: Filter,
}

impl Search {
    pub fn new(providers: Vec<Box<dyn Provider>>) -> Self {
        Self { providers, dialog: None }
    }

    pub fn open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (mut items, mut start, mut heads) = (Vec::new(), Vec::new(), Vec::new());
        for provider in &self.providers {
            let (found, at) = (provider.find(cx), items.len());
            for (head, rows) in found.groups.into_iter().filter(|(_, rows)| !rows.is_empty()) {
                if start.len() == SHOWN {
                    break;
                }
                heads.push((start.len(), head));
                start.extend(rows.into_iter().take(SHOWN - start.len()).map(|row| at + row));
            }
            items.extend(found.items);
        }
        self.dismiss(window, cx);
        let view = cx.new(|cx| {
            let filter = Filter::new(key::PICKER_FIND_FILTER, Open::filter_mut, Open::refilter, Open::choose, window, cx);
            // Provider labels and search terms belong to the locale at open.
            cx.observe_global_in::<Texts>(window, |open: &mut Open, window, cx| open.dialog.close(window, cx)).detach();
            Open { dialog: None, items, start, heads, filter }
        });
        self.dialog = show(listed(key::PICKER_FIND_TITLE, 520., view.clone(), cx), window, cx);
        view.update(cx, |open, cx| {
            open.dialog = self.dialog.clone();
            open.filter.focus(window, cx);
            open.refilter(cx);
        });
    }

    pub fn dismiss(&mut self, window: &mut Window, cx: &mut App) {
        self.dialog.close(window, cx);
    }
}

impl Open {
    fn filter_mut(&mut self) -> Option<&mut Filter> {
        Some(&mut self.filter)
    }

    fn refilter(&mut self, cx: &mut Context<Self>) {
        let query = self.filter.query(cx);
        let rows = match query.is_empty() {
            true => self.start.clone(),
            false => rank(&self.items, &query, SHOWN, |item| (&item.search, &item.english, item.tier as u8)),
        };
        self.filter.show(rows);
        cx.notify();
    }

    fn choose(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if self.dialog.is_open(cx)
            && let Some(item) = self.items.get(index)
        {
            self.dialog.close(window, cx);
            (item.run)(window, cx);
        }
    }
}

impl Render for Open {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let blank = self.filter.query(cx).is_empty();
        let heads: &[(usize, SharedString)] = if blank { &self.heads } else { &[] };
        let rows = self
            .filter
            .shown
            .iter()
            .enumerate()
            .map(|(row, &index)| {
                let item = &self.items[index];
                let head = heads.iter().take_while(|(first, _)| *first <= row).last().map(|(_, head)| head);
                let tag = if head == Some(&item.tag) { SharedString::default() } else { item.tag.clone() };
                choice(("found", index), item.name.clone(), item.icon, row == self.filter.selected, cx)
                    .on_activate(cx.listener(move |view, _, window, cx| view.choose(index, window, cx)))
                    .child(tags(item.meta.clone(), tag, cx))
            })
            .collect();
        let title = t(cx, key::PICKER_FIND_TITLE);
        let at = heads.iter().map(|&(at, _)| at).collect();
        let field = self.filter.driving(title.clone(), at, Self::filter_mut, cx);
        let (scroll, selected) = (&self.filter.scroll, self.filter.selected);
        let list = grouped(area("found", scroll), title, rows, heads, selected, cx);
        body(None, key::PICKER_FIND, field, list, scroll, self.filter.shown.is_empty() && !blank, cx)
    }
}
