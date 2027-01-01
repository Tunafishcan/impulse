//! The popovers of a map of the user's own: a name before it is made, and later another name or its end.

use std::rc::Rc;

use gpui_kit::{
    App, Context, Div, Entity, IntoElement, Render, Stateful, Subscription, Window,
    base::Align,
    component::{h_flex, input::InputState, v_flex},
    prelude::*,
    px,
};
use model::MapOffer;
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Popover, PopoverHandle, Press, Size, Variant, button, popover, text, text_field},
};

use super::Maps;
use crate::ui::{
    dialog::{ask, captioned, form},
    input::{form_input, trimmed},
    key,
    text::t,
};

const WIDTH: f32 = 300.;

type Made = Rc<dyn Fn(&mut Window, &mut App)>;

/// `trigger` makes one for the open game, named first; then `made` runs.
pub fn add_map(trigger: Stateful<Div>, maps: &Entity<Maps>, made: impl Fn(&mut Window, &mut App) + 'static, cx: &App) -> Popover {
    let (maps, made): (_, Made) = (maps.clone(), Rc::new(made));
    popover(t(cx, key::MAP_OWN_ADD), trigger, move |popover, window, cx| {
        // Another game may open under it.
        let form = format!("map-own-new:{}", maps.read(cx).game().map(ToString::to_string).unwrap_or_default());
        window.use_keyed_state(form, cx, |window, cx| Form::new(maps, None, popover.clone(), made, window, cx))
    })
    .align(Align::Start)
    .width(px(WIDTH))
}

/// The name of `map` and its delete, under its `tab`.
pub(super) fn edit_map(tab: Stateful<Div>, map: MapOffer, maps: &Entity<Maps>, cx: &App) -> Popover {
    let maps = maps.clone();
    popover(t(cx, key::MAP_OWN_RENAME), tab, move |popover, window, cx| {
        // Another tab's may open while this one closes.
        window.use_keyed_state(format!("map-own-edit:{}", map.id), cx, |window, cx| {
            Form::new(maps, Some(map), popover.clone(), Rc::new(|_, _| ()), window, cx)
        })
    })
    .align(Align::Start)
    .width(px(WIDTH))
}

struct Form {
    maps: Entity<Maps>,
    /// `None` makes one.
    map: Option<MapOffer>,
    name: Entity<InputState>,
    popover: PopoverHandle,
    made: Made,
    fresh: bool,
    _typed: Subscription,
}

impl Form {
    fn new(
        maps: Entity<Maps>,
        map: Option<MapOffer>,
        popover: PopoverHandle,
        made: Made,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let (name, typed) = form_input(key::MAP_OWN_RENAME, Self::keep, window, cx);
        let now = map.as_ref().map_or_else(|| maps.read(cx).next_name(cx), |map| map.name.clone().into());
        name.update(cx, |name, cx| name.set_value(now, window, cx));
        Self { maps, map, name, popover, made, fresh: true, _typed: typed }
    }

    fn keep(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(name) = trimmed(&self.name, cx) else { return };
        self.popover.close(window, cx);
        self.maps.update(cx, |maps, cx| match &self.map {
            // An untouched name must not undo a rename that came from another PC meanwhile.
            Some(map) if name == map.name => {}
            Some(map) => maps.rename_own(&map.id, &name, cx),
            None => maps.create_own(&name, cx),
        });
        (self.made)(window, cx);
    }

    fn delete(&self, window: &mut Window, cx: &mut App) {
        let Some(map) = &self.map else { return };
        self.popover.close(window, cx);
        let (maps, id) = (self.maps.clone(), map.id.clone());
        let delete = move |_: &mut Window, cx: &mut App| maps.update(cx, |maps, cx| maps.delete_own(&id, cx));
        ask((key::MAP_OWN_DELETE_TITLE, key::MAP_OWN_DELETE_ASK, key::MAP_DELETE), &map.name, delete, window, cx);
    }
}

impl Render for Form {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if std::mem::take(&mut self.fresh) {
            // After the popover took the focus for itself.
            let name = self.name.clone();
            window.defer(cx, move |window, cx| {
                name.update(cx, |name, cx| {
                    name.focus(window, cx);
                    name.select_all(window, cx);
                });
            });
        }
        let tk = tokens(cx);
        let save = if self.map.is_some() { key::MAP_OWN_SAVE } else { key::MAP_OWN_CREATE };
        let save = button("map-own-save", t(cx, save), Variant::Solid, Role::Accent, Size::Md, cx)
            .on_press_unless(trimmed(&self.name, cx).is_none(), cx.listener(|form, _, window, cx| form.keep(window, cx)));
        let foot = h_flex().gap(tk.u(2.)).justify_end();
        let foot = foot.when(self.map.is_some(), |foot| {
            let delete = button("map-own-delete", t(cx, key::MAP_OWN_DELETE), Variant::Ghost, Role::Danger, Size::Md, cx);
            foot.justify_between().child(delete.on_press(cx.listener(|form, _, window, cx| form.delete(window, cx))))
        });
        let about = self.map.is_none().then(|| text(Text::Hint, t(cx, key::MAP_OWN_ABOUT), cx).text_color(tk.color.text_3));
        let name = captioned(key::MAP_OWN_RENAME, cx).child(text_field(&self.name, t(cx, key::MAP_OWN_RENAME)));
        form(cx).child(v_flex().gap(tk.u(2.)).child(name).children(about)).child(foot.child(save))
    }
}
