use client::map::screen::Side;
use gpui_kit::{
    AnyView, AvailableSpace, Context, Div, Focusable, IntoElement, MouseButton, StyleRefinement, canvas, component::h_flex,
    container_query, div, prelude::*, px,
};
use tweak_ui::{tokens, widgets::chrome};

use super::{BUTTON, CARD_WIDTH, CONTROLS, MARGIN, MapView, PINS_WIDTH, sidebar, tie::MARKER};

impl MapView {
    pub(super) fn body(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let map = self.canvas();
        let side = self.side;
        let panel: Option<(AnyView, f32)> = match side {
            Side::Places => Some((self.sidebar.clone().into(), sidebar::WIDTH)),
            Side::Pins => Some((self.pins.clone().into(), PINS_WIDTH)),
            Side::Hidden => None,
        };
        let view = cx.entity();
        let dismiss = cx.listener(|view, _, window, cx| view.show_side(Side::Hidden, window, cx));
        container_query(move |size, window, cx| {
            let row = h_flex().relative().size_full().items_start();
            let Some((panel, width)) = panel else { return row.child(map) };
            let left = side == Side::Places;
            let over = size.width < px(width + CARD_WIDTH + 2. * MARGIN);
            let (entering, reveal) = view.update(cx, |view, _| {
                let was_over = std::mem::replace(&mut view.side_over, over);
                (!was_over && over, std::mem::take(&mut view.reveal_card))
            });
            if !over {
                let panel = panel.cached(StyleRefinement::default().w(px(width)).h_full().flex_none());
                return if left { row.child(panel).child(map) } else { row.child(map).child(panel) };
            }
            if reveal {
                window.defer(cx, move |window, cx| view.update(cx, |view, cx| view.show_side(Side::Hidden, window, cx)));
                return row.child(map);
            }
            if entering {
                let map = view.read(cx);
                let stage = map.stage.clone();
                let focus = if left { map.sidebar.focus_handle(cx) } else { map.pins.focus_handle(cx) };
                if (stage.read(cx).has_focus(window) || map.focus.contains_focused(window, cx)) && !focus.contains_focused(window, cx) {
                    focus.focus(window, cx);
                }
                window.defer(cx, move |_, cx| stage.update(cx, |stage, cx| stage.close(cx)));
            }
            let shade = div().absolute().inset_0().occlude().bg(tokens(cx).color.scrim).on_mouse_down(MouseButton::Left, dismiss);
            let panel = chrome(cx)
                .absolute()
                .top_0()
                .bottom_0()
                .map(|panel| if left { panel.left_0() } else { panel.right_0() })
                .w(px(width).min(size.width))
                .occlude()
                .child(panel.cached(StyleRefinement::default().size_full()));
            // Occlusion alone leaves Tab and the map's shortcuts live behind the drawer.
            let behind = canvas(
                move |bounds, window, cx| {
                    let mut map = map.size_full().into_any_element();
                    window.with_inert(true, |window| {
                        map.prepaint_as_root(bounds.origin, bounds.size.map(AvailableSpace::Definite), window, cx)
                    });
                    map
                },
                |_, mut map, window, cx| window.with_inert(true, |window| map.paint(window, cx)),
            );
            row.child(behind.size_full()).child(shade).child(panel)
        })
        .flex_1()
        .min_h_0()
    }

    fn canvas(&self) -> Div {
        // The marker over ZOOM's plate, where FOLLOW ME stands once the map is tied.
        let up = MARGIN + CONTROLS - BUTTON - (MARKER - BUTTON) / 2.;
        let tie = StyleRefinement::default().absolute().left(px(MARGIN)).right(px(MARGIN)).bottom(px(up)).h(px(MARKER));
        let inset = StyleRefinement::default().absolute().top(px(MARGIN)).bottom(px(MARGIN)).left_0().right(px(MARGIN));
        div()
            .relative()
            .flex_1()
            .min_w_0()
            .h_full()
            .child(self.stage.clone().cached(StyleRefinement::default().size_full()))
            .child(self.download.clone().cached(inset))
            .child(self.reminder.clone().cached(StyleRefinement::default().absolute().top(px(MARGIN)).left(px(MARGIN))))
            .child(self.compare.clone().cached(StyleRefinement::default().absolute().top(px(MARGIN)).left_0().right_0()))
            .child(self.tie.clone().cached(tie))
            .child(self.card.clone().cached(StyleRefinement::default().absolute().top_0().left_0().size_full()))
    }
}
