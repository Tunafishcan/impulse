//! The buttons an article asks for by a note under a title: `<!-- tour: onboarding -->` starts a tour,
//! `<!-- open: settings-overlay -->` opens a page of Settings.

use gpui_kit::{App, SharedString};
use i18n::Key;

use super::tours::{self, Guided};
use crate::{
    settings::SettingsTab,
    ui::{assets::Icon, key, text::t},
};

#[derive(Clone, Copy)]
pub(super) enum Button {
    Tour(&'static Guided),
    Settings(SettingsTab, Key, &'static str),
}

impl Button {
    pub(super) fn of((kind, value): (&str, &str)) -> Option<Self> {
        match kind {
            "tour" => tours::guided(value).filter(|guided| guided.keywords.is_some()).map(Self::Tour),
            "open" => SettingsTab::all().find(|(_, name, _)| name.0 == value).map(|(tab, name, glyph)| Self::Settings(tab, name, glyph)),
            _ => None,
        }
    }

    pub(super) fn face(self, cx: &App) -> (SharedString, &'static str) {
        match self {
            Self::Tour(guided) => (t(cx, guided.title), Icon::Play.path()),
            Self::Settings(_, name, glyph) => (format!("{} › {}", t(cx, key::SETTINGS), t(cx, name)).into(), glyph),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_note_of_the_wiki_is_a_button() {
        let notes = || wiki::pages("en").iter().flat_map(|page| &page.blocks).flat_map(|block| &block.notes);
        let unknown: Vec<_> = notes().filter(|note| Button::of(**note).is_none()).collect();
        assert_eq!(unknown, [&("", ""); 0]);
        assert!(notes().count() > 0);
    }
}
