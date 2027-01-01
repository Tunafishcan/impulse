//! HELP's share of the search everywhere: its tours, the wiki's pages and their sections, found by their titles.

use std::rc::Rc;

use gpui_kit::{App, SharedString, WeakEntity};
use wiki::Place;

use super::{Help, pages, tours};
use crate::{
    search::{Found, Item, Provider, Tier},
    ui::{
        Run,
        assets::Icon,
        key,
        text::{english, t},
    },
};

pub(super) struct Finds(pub(super) WeakEntity<Help>);

impl Finds {
    /// `english`: the title in English, the same while the user reads it.
    fn section(&self, title: &'static str, english: &str, tag: SharedString, place: Place) -> Item {
        let help = self.0.clone();
        let run: Run = Rc::new(move |window, cx| _ = help.update(cx, |help, cx| help.open_at(place, window, cx)));
        let english = if english == title { String::new() } else { english.to_lowercase() };
        Item::command(title.into(), english, tag, Icon::Help.path(), run)
    }
}

impl Provider for Finds {
    fn find(&self, cx: &App) -> Found {
        let tag = t(cx, key::HELP);
        let mut items: Vec<_> = tours::listed("", cx)
            .map(|guided| {
                let help = self.0.clone();
                let run: Run = Rc::new(move |window, cx| _ = help.update(cx, |help, cx| help.start(guided.tour, window, cx)));
                Item::command(t(cx, guided.title), english(cx, guided.title), tag.clone(), Icon::Play.path(), run)
            })
            .collect();
        for (page, (shown, english)) in pages(cx).iter().zip(wiki::pages("en")).enumerate() {
            items.push(self.section(shown.title, english.title, tag.clone(), Place { page, block: None }));
            let titled = shown.blocks.iter().zip(&english.blocks).enumerate().filter(|(_, (block, _))| !block.title.is_empty());
            items.extend(titled.map(|(block, (titled, english))| {
                self.section(titled.title, english.title, shown.title.into(), Place { page, block: Some(block) })
            }));
        }
        items.iter_mut().for_each(|item| item.tier = Tier::Help);
        Found { items, groups: Vec::new() }
    }
}
