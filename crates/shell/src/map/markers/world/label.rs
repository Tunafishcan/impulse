//! A pin's label, and its parts, each drawn once: a distance that changes draws nothing anew.

use std::{borrow::Cow, sync::Arc};

use gpui_kit::{App, RenderImage, SharedString};

use super::super::svg::{TextRun, picture};
use crate::ui::text::metre;

pub struct Label {
    /// With its group, which only a flag tells.
    pub name: Option<(SharedString, Option<SharedString>)>,
    /// The most of a line before the label is scaled; in a flag a group shares its own with the distance.
    pub room: u16,
    /// Metres.
    pub distance: f64,
}

/// Names and groups are with the room they have.
#[derive(PartialEq, Eq, Hash)]
pub enum LabelPart {
    /// How many a pin stands for.
    Count(usize),
    /// A plate's ends; a name begins it as well.
    Start,
    End,
    Name(SharedString, u16),
    Group(SharedString, u16),
    Digit(Backing, char),
    /// By `Texts::revision`.
    Metre(Backing, u64),
    Flag {
        name: Option<(SharedString, u16)>,
        fill: u32,
        /// Of the line under the name, in pixels.
        long: u16,
    },
}

/// What a distance is written on.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Backing {
    /// Made of the parts themselves.
    Plate,
    /// A part of its own, under the rest.
    Flag,
}

/// The game's sampler mixes in a pixel beyond an edge.
const OVERLAP: u16 = 1;

/// Of a plate.
const HEIGHT: f32 = 22.;
const FONT: f32 = 13.;
const SMALL: f32 = 11.;
const PAD: f32 = HEIGHT / 2.;
/// After its name.
const SPACE: f32 = 8.;

/// Of the pin's color, along its edge.
const BAR: f32 = 3.;
const FLAG_PAD: f32 = 8.;
const NAME: f32 = 20.;
/// Of a flag's lower line.
pub(super) const DETAIL: f32 = 15.;
/// From a flag's edge to its words.
pub(super) const INSET: f32 = BAR + FLAG_PAD;

impl LabelPart {
    /// How far it goes under its neighbours, on the left and on the right.
    pub fn overlap(&self) -> u16 {
        match self {
            Self::Start | Self::End | Self::Name(..) | Self::Digit(Backing::Plate, _) | Self::Metre(Backing::Plate, _) => OVERLAP,
            _ => 0,
        }
    }

    pub fn draw(&self, scale: f32, cx: &App) -> Option<Arc<RenderImage>> {
        match self {
            Self::Count(count) => badge(*count, scale, cx),
            Self::Start => plate([true, false], None, scale, cx),
            Self::End => plate([false, true], None, scale, cx),
            Self::Name(name, room) => {
                let words = TextRun { text: (&**name).into(), size: FONT * scale, weight: "600", opacity: 1., left: PAD * scale };
                plate([true, false], Some((words.cut_to(f32::from(*room) * scale, cx), SPACE)), scale, cx)
            }
            Self::Group(group, room) => {
                let group = faint(&**group, SMALL).cut_to(f32::from(*room), cx);
                detail(format!("{}\u{a0}·", group.text), 4., scale, cx)
            }
            Self::Digit(backing, digit) => backing.write(digit.to_string(), scale, cx),
            Self::Metre(backing, _) => backing.write(metre(cx), scale, cx),
            Self::Flag { name, fill, long } => flag(name.as_ref(), *fill, f32::from(*long) / scale, scale, cx),
        }
    }
}

impl Backing {
    fn write(self, text: String, scale: f32, cx: &App) -> Option<Arc<RenderImage>> {
        match self {
            Self::Plate => plate([false; 2], Some((faint(text, FONT * scale), 0.)), scale, cx),
            Self::Flag => detail(text, 0., scale, cx),
        }
    }
}

fn faint<'a>(text: impl Into<Cow<'a, str>>, size: f32) -> TextRun<'a> {
    TextRun { text: text.into(), size, weight: "400", opacity: 0.75, left: 0. }
}

/// In pixels.
pub fn plate_height(scale: f32) -> f32 {
    (HEIGHT * scale).round()
}

/// A part of a plate: which of its ends are the plate's own, and its words with the space after them. Elsewhere the plate goes on.
fn plate([starts, ends]: [bool; 2], words: Option<(TextRun, f32)>, scale: f32, cx: &App) -> Option<Arc<RenderImage>> {
    let overlap = f32::from(OVERLAP);
    let wide = match &words {
        Some((words, after)) => words.left + words.width(cx)? + after * scale,
        None => PAD * scale,
    };
    let (width, height) = (wide.ceil() + 2. * overlap, plate_height(scale));
    let from = if starts { overlap } else { -height };
    let to = if ends { width - overlap } else { width + height };
    let text = words.map_or_else(String::new, |(words, _)| TextRun { left: words.left + overlap, ..words }.svg(HEIGHT * scale));
    let body = format!(
        r##"<rect x="{from}" width="{}" height="{height}" rx="{}" fill="#0b0d12" fill-opacity="0.8"/>{text}"##,
        to - from,
        height / 2.
    );
    picture([0., 0., width, height], &body, 1., cx)
}

/// On a pin's shoulder.
fn badge(count: usize, scale: f32, cx: &App) -> Option<Arc<RenderImage>> {
    let words = TextRun { text: count.to_string().into(), size: SMALL, weight: "700", opacity: 1., left: 0. };
    let (wide, height) = (words.width(cx)?, 17.);
    let width = (wide + 9.).max(height);
    let words = TextRun { left: (width - wide) / 2., ..words };
    let body = format!(
        r##"<rect x="0.5" y="0.5" width="{}" height="16" rx="8" fill="#080b12" stroke="#fff" stroke-opacity="0.4"/>{}"##,
        width - 1.,
        words.svg(height)
    );
    picture([0., 0., width, height], &body, scale, cx)
}

/// With two lines, or with one.
pub(super) fn flag_height(named: bool) -> f32 {
    if named { 34. } else { 22. }
}

/// With its name on it, and room for a line as `long` under it.
fn flag(name: Option<&(SharedString, u16)>, fill: u32, long: f32, scale: f32, cx: &App) -> Option<Arc<RenderImage>> {
    let words = name.map(|(name, room)| {
        let words = TextRun { text: (&**name).into(), size: FONT, weight: "600", opacity: 1., left: INSET };
        words.cut_to(f32::from(*room), cx)
    });
    let height = flag_height(name.is_some());
    let wide = words.as_ref().map_or(Some(0.), |words| words.width(cx))?;
    let width = INSET + wide.max(long) + FLAG_PAD;
    let body = format!(
        r##"<path d="M2 0H{}a8 8 0 0 1 8 8V{}a8 8 0 0 1-8 8H2a2 2 0 0 1-2-2V2a2 2 0 0 1 2-2Z" fill="#0b0d12" fill-opacity="0.8"/><path d="M{BAR} 0H2a2 2 0 0 0-2 2V{}a2 2 0 0 0 2 2H{BAR}Z" fill="#{fill:06x}"/>{}"##,
        width - 8.,
        height - 8.,
        height - 2.,
        words.map_or_else(String::new, |words| words.svg(NAME))
    );
    on_whole_pixels([width, height], &body, scale, cx)
}

/// Words of a flag's lower line.
fn detail(text: String, after: f32, scale: f32, cx: &App) -> Option<Arc<RenderImage>> {
    let words = faint(text, SMALL);
    on_whole_pixels([words.width(cx)? + after, DETAIL], &words.svg(DETAIL), scale, cx)
}

/// Not stretched to them: the box grows instead.
fn on_whole_pixels(size: [f32; 2], body: &str, scale: f32, cx: &App) -> Option<Arc<RenderImage>> {
    let [width, height] = size.map(|side| (side * scale).ceil() / scale);
    picture([0., 0., width, height], body, scale, cx)
}
