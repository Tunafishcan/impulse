//! The ways a pin goes while it is moved: a cross for the sides and the height, and a road on the ground for farther and closer,
//! wide by the player and narrow far off. The keys lie at its ends.

use std::{fmt::Write, sync::Arc};

use client::bindings::Global;
use gpui_kit::{App, RenderImage, SharedString};

use crate::map::markers::svg::{FAMILY, TextRun, escaped, picture};

/// Around the pin's place.
const VIEW: [f32; 4] = [-124., -140., 248., 240.];
const SIDES: u32 = 0xff8b80;
const HEIGHT: u32 = 0x8fe388;
const DEPTH: u32 = 0x7fc4ff;
/// Where the cross's arms meet, over the pin's place.
const MIDDLE: f32 = -16.;

/// By their keys: where each lies, its size and color.
const ENDS: [(Global, [f32; 2], f32, u32); 6] = [
    (Global::PinLeft, [-84., -16.], 1., SIDES),
    (Global::PinRight, [84., -16.], 1., SIDES),
    (Global::PinUp, [0., -100.], 1., HEIGHT),
    (Global::PinDown, [0., 58.], 1., HEIGHT),
    (Global::PinFar, [58., -74.], 0.86, DEPTH),
    (Global::PinNear, [-74., 58.], 1.14, DEPTH),
];

/// The road's ends, how wide it begins, and how many times farther its end is.
const NEAR: [f32; 2] = [-60., 44.];
const FAR: [f32; 2] = [45., -61.];
const WIDE: f32 = 40.;
const DEEP: f32 = 4.6;
const BARS: u8 = 8;

/// A bar of the road, `away` times as far as its near end: its middle and half its width.
fn across(away: f32) -> [f32; 3] {
    let at = |i: usize| {
        let vanishes = (FAR[i] - NEAR[i] / DEEP) / (1. - 1. / DEEP);
        vanishes + (NEAR[i] - vanishes) / away
    };
    [at(0), at(1), WIDE / away / 2.]
}

/// In pixels at the size of 1, what of the picture lies on the pin's place.
pub(super) fn tip() -> [f32; 2] {
    [-VIEW[0], -VIEW[1]]
}

pub(super) fn road(keys: &[Option<SharedString>; 6], scale: f32, cx: &App) -> Option<Arc<RenderImage>> {
    let [near, far] = [1., DEEP].map(across);
    let corners = [(near, -1.), (near, 1.), (far, 1.), (far, -1.)].map(|([x, y, half], side)| format!("{},{y}", x + side * half));
    let mut art = format!(
        r##"<polygon points="{}" fill="#{DEPTH:06x}" fill-opacity="0.3" stroke="#{DEPTH:06x}" stroke-width="1.5" stroke-linejoin="round"/>"##,
        corners.join(" ")
    );
    let mut line = |[x1, y1]: [f32; 2], [x2, y2]: [f32; 2], color: u32, wide: f32| {
        let dark = wide + 1.5;
        let _ = write!(
            art,
            r##"<path d="M{x1} {y1}L{x2} {y2}" stroke="#080b12" stroke-opacity="0.6" stroke-width="{dark}"/><path d="M{x1} {y1}L{x2} {y2}" stroke="#{color:06x}" stroke-width="{wide}"/>"##
        );
    };
    for bar in 1..=BARS {
        let [x, y, half] = across(1. + (DEEP - 1.) * f32::from(bar) / f32::from(BARS + 1));
        line([x - half, y], [x + half, y], DEPTH, (half / 5.).max(1.));
    }
    for &(_, [x, y], _, color) in &ENDS[..4] {
        let along = |part: f32| [x * part, MIDDLE + (y - MIDDLE) * part];
        line(along(0.26), along(0.82), color, 2.);
    }
    for ((_, at, size, color), key) in ENDS.iter().zip(keys) {
        art += &key.as_ref().and_then(|key| keycap(key, *at, *size, *color, cx)).unwrap_or_default();
    }
    picture(VIEW, &art, scale, cx)
}

/// A key's cap round `at`.
fn keycap(key: &str, [x, y]: [f32; 2], size: f32, color: u32, cx: &App) -> Option<String> {
    let words = TextRun { text: key.into(), size: 11., weight: "700", opacity: 1., left: 0. };
    let width = (words.width(cx)? + 12.).max(24.);
    Some(format!(
        r##"<g transform="translate({x} {y}) scale({size})"><rect x="{}" y="-11" width="{width}" height="22" rx="5" fill="#{color:06x}" stroke="#080b12" stroke-opacity="0.7" stroke-width="1.5"/>
        <text y="4" text-anchor="middle" font-family="{FAMILY}" font-size="11" font-weight="700" fill="#080b12">{}</text></g>"##,
        width / -2.,
        escaped(key)
    ))
}

pub(super) fn keys(of: impl Fn(Global) -> Option<SharedString>) -> [Option<SharedString>; 6] {
    ENDS.map(|(global, ..)| of(global))
}
