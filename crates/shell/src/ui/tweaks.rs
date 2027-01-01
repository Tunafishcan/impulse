//! Compact settings shared by sidebars and dock menus.

use gpui_kit::{AnyElement, App, Div, IntoElement, SharedString, component::h_flex, prelude::*, px};
use i18n::Key;
use tweak_ui::{
    Text, tokens,
    widgets::{Side, Size, Slider, WithTip, icon, switch, text, tip},
};

use super::{assets::Icon, text::t};

/// A settings panel's, from its sides.
pub const INSET: f32 = 3.5;

pub fn titled(title: Key, help: Option<Key>, cx: &App) -> AnyElement {
    let tk = tokens(cx);
    let title =
        h_flex().id(title.0).min_w_0().gap(tk.u(1.)).child(text(Text::Meta, t(cx, title), cx).min_w_0().text_color(tk.color.text_2));
    let Some(help) = help else { return title.into_any_element() };
    let glyph = icon(Icon::Info.path(), 13., tk.color.text_3).flex_none();
    title.child(glyph).tip(tip(t(cx, help)).side(Side::Left)).into_any_element()
}

pub fn toggle(
    id: &'static str,
    name: SharedString,
    on: bool,
    set: impl Fn(bool, &mut App) + 'static,
    cx: &App,
) -> tweak_ui::widgets::Switch {
    switch(id, name, on, cx).size(Size::Sm).on_press(move |_, window, cx| {
        set(!on, cx);
        window.refresh();
    })
}

/// Steps need not be equally spaced, and a saved value may lie between them.
pub fn stops<T: Copy + Into<u32> + 'static>(
    id: &'static str,
    name: SharedString,
    options: &'static [T],
    now: T,
    shown: SharedString,
    set: impl Fn(T, &mut App) + 'static,
    cx: &App,
) -> Div {
    let tk = tokens(cx);
    let last = options.len() - 1;
    let at = options.iter().enumerate().min_by_key(|(_, option)| (**option).into().abs_diff(now.into())).map_or(0, |(at, _)| at);
    let slider = Slider::new(id, name, at as f32, (0., last as f32), move |value, window, cx| {
        set(options[(value.round() as usize).min(last)], cx);
        window.refresh();
    })
    .steps(options.len() as u8)
    .when(!tk.character.ticks, |slider| slider.w(px(96.)));
    h_flex().flex_none().gap(tk.u(2.)).child(text(Text::Meta, shown, cx).text_color(tk.color.text_3)).child(slider)
}
