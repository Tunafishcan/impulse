//! Settings: a rail beside the active page, a search over the rail. Other slices supply their own pages.

use client::looks::Refused;
use gpui_kit::{
    App, Context, Div, Entity, EventEmitter, IntoElement, Render, ScrollHandle, Window,
    component::{input::InputState, v_flex},
    prelude::*,
    px,
};
use i18n::Key;
use model::SourceId;
use tweak_ui::{
    Role, tokens,
    widgets::{Anchor, DialogHandle, Spotted, badge, spot, tabs},
};

use super::{
    Prefs, Settings, SourcesView, TabView,
    appearance::{LookFields, Matches},
    index::Fold,
    proxy::proxy_field,
    search::Finder,
};
use crate::ui::{
    assets::Icon,
    dialog::{Kept, beside, paged, rail, show},
    key, redraw_on,
    text::t,
};

/// Links from outside Settings and from its search.
#[derive(Clone, Copy)]
pub enum Destination {
    Tab(Tab),
    /// A row on its page, scrolled to and flashed once what it sits in is open.
    Row(Tab, Anchor, Option<Within>),
}

/// What of a page a row is drawn in.
#[derive(Clone, Copy)]
pub enum Within {
    Fold(Fold),
    /// The tab of Sources, by its place.
    Source(usize),
}

impl Destination {
    pub const SYNC: Self = Self::Tab(Tab::Sync);
}

#[derive(Clone, Copy, PartialEq)]
pub enum Tab {
    Appearance,
    Sources,
    Overlay,
    Hotkeys,
    Sounds,
    App,
    Resources,
    Sync,
    Plugins,
    About,
}

const TABS: [(Tab, Key, &str); 10] = [
    (Tab::Appearance, key::SETTINGS_APPEARANCE, Icon::Palette.path()),
    (Tab::Sources, key::SETTINGS_SOURCES, Icon::Cpu.path()),
    (Tab::Overlay, key::SETTINGS_OVERLAY, Icon::Layers.path()),
    (Tab::Hotkeys, key::SETTINGS_HOTKEYS, Icon::Keyboard.path()),
    (Tab::Sounds, key::SETTINGS_SOUNDS, Icon::Volume.path()),
    (Tab::App, key::SETTINGS_APP, Icon::Settings.path()),
    (Tab::Resources, key::SETTINGS_RESOURCES, Icon::Drive.path()),
    (Tab::Sync, key::SETTINGS_SYNC, Icon::Cloud.path()),
    (Tab::Plugins, key::SETTINGS_PLUGINS, Icon::Code.path()),
    (Tab::About, key::SETTINGS_ABOUT, Icon::Info.path()),
];

impl Tab {
    /// Every page with its name and glyph, in the rail's order.
    pub fn all() -> impl Iterator<Item = (Tab, Key, &'static str)> {
        TABS.iter().copied()
    }
}

/// The dialog's open list: the languages, the stages or a font picker's families.
#[derive(PartialEq)]
pub(super) enum Menu {
    Language,
    Stage,
    Font(Matches),
}

/// Which folds of the APPEARANCE tab are open.
#[derive(Default)]
pub(super) struct Folds([bool; 3]);

impl Folds {
    pub(super) fn is_open(&self, fold: Fold) -> bool {
        self.0[fold as usize]
    }

    pub(super) fn set(&mut self, fold: Fold, open: bool) {
        self.0[fold as usize] = open;
    }
}

/// The tabs other slices draw.
pub struct Tabs {
    pub scroll: ScrollHandle,
    pub overlay: TabView,
    pub hotkeys: TabView,
    pub sounds: TabView,
    pub resources: TabView,
    pub sync: TabView,
    pub plugins: TabView,
    pub about: TabView,
}

impl Tabs {
    /// The page another slice draws as `tab`; `None` for Settings' own.
    pub(super) fn of(&self, tab: Tab) -> Option<&TabView> {
        Some(match tab {
            Tab::Overlay => &self.overlay,
            Tab::Hotkeys => &self.hotkeys,
            Tab::Sounds => &self.sounds,
            Tab::Resources => &self.resources,
            Tab::Sync => &self.sync,
            Tab::Plugins => &self.plugins,
            Tab::About => &self.about,
            Tab::Appearance | Tab::Sources | Tab::App => return None,
        })
    }
}

/// A page's widest: a row's name and its control stay in one glance.
const PAGE: f32 = 760.;

/// The page now visible, or `None` when Settings closed.
pub struct Looked(pub Option<Tab>);

pub struct SettingsView {
    pub(super) settings: Entity<Settings>,
    pub(super) sources: Entity<SourcesView>,
    pub(super) look_fields: LookFields,
    pub(super) proxy: Entity<InputState>,
    /// The proxy last typed did not parse.
    pub(super) proxy_refused: bool,
    pub(super) menu: Option<Menu>,
    /// Why the last look was not saved or renamed.
    pub(super) refused: Option<Refused>,
    /// The id of the saved look whose name is being edited.
    pub(super) renaming: Option<u32>,
    pub(super) folds: Folds,
    pub(super) tabs: Tabs,
    tab: Tab,
    pub(super) dialog: Option<DialogHandle>,
    pub(super) finder: Finder,
    /// The setting the search last opened, flashing.
    spotted: Option<Spotted>,
}

impl EventEmitter<Looked> for SettingsView {}

impl SettingsView {
    pub fn new(settings: Entity<Settings>, sources: Entity<SourcesView>, tabs: Tabs, window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe_window_activation(window, |view, window, cx| {
            if window.is_window_active() && view.tab == Tab::Sources && view.is_open(cx) {
                view.sources.update(cx, |sources, cx| sources.refresh(cx));
            }
        })
        .detach();
        redraw_on(&[&settings, &sources], cx);
        let (look_fields, proxy, finder) = (LookFields::new(window, cx), proxy_field(window, cx), Finder::new(window, cx));
        let mut view = Self {
            settings,
            sources,
            look_fields,
            proxy,
            proxy_refused: false,
            menu: None,
            refused: None,
            renaming: None,
            folds: Folds::default(),
            tabs,
            tab: Tab::Appearance,
            dialog: None,
            finder,
            spotted: None,
        };
        view.fields_follow(window, cx);
        view.proxy_follows(window, cx);
        view
    }

    pub fn is_open(&self, cx: &App) -> bool {
        self.dialog.is_open(cx)
    }

    /// On the tab of the last look, as it was left.
    pub fn open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_tab(self.tab, window, cx);
    }

    fn open_tab(&mut self, tab: Tab, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_open(cx) {
            return self.show_tab(tab, cx);
        }
        // What the last look left open or refused is cleared as the next opens: the card drew it through its exit.
        (self.refused, self.renaming) = (None, None);
        let closed = cx.weak_entity();
        let settings = paged(key::SETTINGS, cx.entity(), cx).on_close(move |window, cx| {
            closed
                .update(cx, |view, cx| {
                    if !view.is_open(cx) {
                        view.spotted = None;
                        view.close_lists(cx);
                        view.find_anew(window, cx);
                        cx.emit(Looked(None));
                    }
                })
                .ok();
        });
        self.dialog = show(settings, window, cx);
        self.fields_follow(window, cx);
        self.proxy_follows(window, cx);
        self.show_tab(tab, cx);
    }

    pub fn open_at(&mut self, link: Destination, window: &mut Window, cx: &mut Context<Self>) {
        let (Destination::Tab(tab) | Destination::Row(tab, ..)) = link;
        self.open_tab(tab, window, cx);
        if let Destination::Row(_, row, within) = link {
            match within {
                Some(Within::Fold(fold)) => self.folds.set(fold, true),
                Some(Within::Source(at)) => self.show_source(at, cx),
                None => {}
            }
            // Once its page and what it sits in are drawn.
            self.spotted = Some(spot(row, window, cx));
        }
    }

    /// Opens Sources at what `source` has here.
    pub fn open_source(&mut self, source: &SourceId, window: &mut Window, cx: &mut Context<Self>) {
        self.open_tab(Tab::Sources, window, cx);
        if let Some(at) = self.sources.read(cx).tab_of(source, cx) {
            self.show_source(at, cx);
        }
    }

    fn show_source(&mut self, at: usize, cx: &mut Context<Self>) {
        if self.sources.update(cx, |sources, cx| sources.show(at, cx)) {
            self.tabs.scroll.set_offset(Default::default());
        }
    }

    /// Its own open list and Sources' one.
    pub(super) fn close_lists(&mut self, cx: &mut Context<Self>) {
        self.menu = None;
        self.sources.update(cx, |sources, cx| sources.close_list(cx));
    }

    fn show_tab(&mut self, tab: Tab, cx: &mut Context<Self>) {
        if self.tab != tab {
            self.tabs.scroll.set_offset(Default::default());
        }
        self.tab = tab;
        self.close_lists(cx);
        self.spotted = None;
        if tab == Tab::Sources {
            self.sources.update(cx, |sources, cx| sources.refresh(cx));
        }
        cx.emit(Looked(Some(tab)));
        cx.notify();
    }

    pub fn close(&self, window: &mut Window, cx: &mut App) {
        self.dialog.close(window, cx);
    }

    pub(super) fn edit_prefs(&self, change: impl FnOnce(&mut Prefs), cx: &mut App) {
        self.settings.update(cx, |settings, cx| settings.edit(change, cx));
    }

    fn rail(&self, cx: &Context<Self>) -> Div {
        let index = |tab| TABS.iter().position(|&(id, ..)| id == tab).unwrap_or_default();
        let (alpha, view) = (t(cx, key::ALPHA), cx.weak_entity());
        let labels = TABS.map(|(_, name, _)| t(cx, name));
        let tabs = tabs("settings-tabs", t(cx, key::SETTINGS), labels, index(self.tab), move |at, _, cx| {
            view.update(cx, |view, cx| view.show_tab(TABS[at].0, cx)).ok();
        })
        .vertical()
        .icons(TABS.map(|(_, _, glyph)| glyph))
        .badge(index(Tab::Plugins), alpha.clone(), badge(alpha, Role::Warning).small());
        let pages = match self.searching(cx) {
            true => self.finds_list(cx),
            false => tabs.flex_1().min_h_0().into_any_element(),
        };
        rail(226., cx).child(self.search_field(cx)).child(pages)
    }
}

impl Render for SettingsView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = match (self.tab, self.tabs.of(self.tab)) {
            (_, Some(page)) => page.view.clone().into_any_element(),
            (Tab::Appearance, _) => self.appearance(cx).into_any_element(),
            (Tab::Sources, _) => self.sources.clone().into_any_element(),
            _ => self.app(cx).into_any_element(),
        };
        let tk = tokens(cx);
        let at = TABS.iter().position(|&(id, ..)| id == self.tab).unwrap_or_default();
        let block = || v_flex().flex_none().w_full().max_w(px(PAGE));
        let view = cx.weak_entity();
        let strip = (self.tab == Tab::Sources).then(|| {
            let strip = self.sources.read(cx).strip(move |at, _, cx| _ = view.update(cx, |view, cx| view.show_source(at, cx)), cx);
            v_flex().flex_none().items_center().px(tk.u(8.)).pt(tk.u(1.)).child(block().child(strip))
        });
        let page = v_flex()
            .id("settings-page")
            .flex_1()
            .min_h_0()
            .w_full()
            .items_center()
            .px(tk.u(8.))
            .pt(tk.u(3.))
            .pb(tk.u(7.))
            .overflow_y_scroll()
            .track_scroll(&self.tabs.scroll)
            .child(block().child(body));
        let page = v_flex().size_full().children(strip).child(page);
        beside(self.rail(cx), "settings-pages", at, page, &self.tabs.scroll)
    }
}
