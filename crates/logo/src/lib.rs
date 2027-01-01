//! The brand's mark: a pulse folded from a ribbon, on a dark tile. One vector for the executable's icon file, the copy
//! beside it, and the icons Impulse draws in the user's accent.

use resvg::{
    tiny_skia::{Pixmap, Transform},
    usvg::{Options, Tree},
};
use tweak_theme::Oklch;

/// The beat of the thin pulse on the app's title bar and the panel's, in a 16 px box, from where it leaves the
/// baseline: up, down past it, back.
pub const BEAT: [(f32, f32); 4] = [(0., 0.), (2.6, -4.), (5.4, 4.4), (7.4, 0.)];
/// The accent the mark is designed in, and the icon file's.
pub const EMERALD: u32 = 0x34D399;
const SIZES: [u32; 8] = [16, 20, 24, 32, 40, 48, 64, 256];
// The side of the vector's box.
const SIDE: f32 = 160.;

/// The mark at `size` px in the accent `rgb` (0xRRGGBB): rows of straight RGBA.
pub fn draw(size: u32, rgb: u32) -> Vec<u8> {
    paint(size, rgb).take_demultiplied()
}

/// The executable's icon file: every size Windows asks for, emerald.
pub fn ico() -> Vec<u8> {
    let images = SIZES.map(image);
    let mut file = [0u16, 1, SIZES.len() as u16].iter().flat_map(|word| word.to_le_bytes()).collect::<Vec<u8>>();
    let mut offset = 6 + 16 * images.len();
    for (size, image) in SIZES.iter().zip(&images) {
        // 0 stands for 256.
        let side = *size as u8;
        file.extend([side, side, 0, 0]);
        file.extend([1u16, 32].iter().flat_map(|word| word.to_le_bytes()));
        file.extend([image.len() as u32, offset as u32].iter().flat_map(|word| word.to_le_bytes()));
        offset += image.len();
    }
    images.iter().for_each(|image| file.extend(image));
    file
}

/// Plain bitmaps, only the largest a PNG: a packed resource section looks like a hidden payload to some antiviruses.
fn image(size: u32) -> Vec<u8> {
    if size == 256 {
        return png(size);
    }
    // The header counts the mask as a second half: a bit per pixel, rows of whole words, left empty as alpha does its job.
    let mut file = [40, size, size * 2, 1 | 32 << 16, 0, 0, 0, 0, 0, 0].map(u32::to_le_bytes).concat();
    for row in draw(size, EMERALD).chunks(size as usize * 4).rev() {
        file.extend(row.chunks(4).flat_map(|pixel| [pixel[2], pixel[1], pixel[0], pixel[3]]));
    }
    file.resize(file.len() + (size.div_ceil(32) * 4 * size) as usize, 0);
    file
}

/// The mark as a PNG, emerald.
pub fn png(size: u32) -> Vec<u8> {
    paint(size, EMERALD).encode_png().expect("a pixmap encodes")
}

/// The mark as a vector, emerald: for a size the icon file lacks.
pub fn svg() -> String {
    vector(EMERALD)
}

fn paint(size: u32, rgb: u32) -> Pixmap {
    let tree = Tree::from_str(&vector(rgb), &Options::default()).expect("our own vector parses");
    let mut pixmap = Pixmap::new(size, size).expect("a positive size");
    let scale = size as f32 / SIDE;
    resvg::render(&tree, Transform::from_scale(scale, scale), &mut pixmap.as_mut());
    pixmap
}

/// The mark in the accent `rgb`. The colors here are the emerald's.
fn vector(rgb: u32) -> String {
    let accent = Oklch::from_hex(rgb);
    let [top, foot, shine] = [0x102B32, 0x080F1B, 0x1C7666].map(|color| css(tinted(color, accent)));
    let [fold_1, fold_2, fold_3, fold_4] = [0x00876C, 0x6BFFE1, EMERALD, 0x08765B].map(|color| css(lit(color, accent)));
    let [left_1, left_2, right_1, right_2] = [0x38D899, 0x91FFE2, 0x09B493, 0x4EFFBA].map(|color| css(lit(color, accent)));
    // The wings lie on the whole ribbon: no seam shows beside its fold. The shadow is the ribbon's own filter: Qt before
    // 6.7 has none (KDE's menu), and drops the shadow alone.
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {SIDE} {SIDE}">
<defs>
<linearGradient id="tile" x2="0" y2="1"><stop stop-color="{top}"/><stop offset="1" stop-color="{foot}"/></linearGradient>
<radialGradient id="shine" cx=".76" cy="-.26" r=".9"><stop stop-color="{shine}" stop-opacity=".88"/><stop offset="1" stop-color="{shine}" stop-opacity="0"/></radialGradient>
<linearGradient id="fold" x2="0" y2="1"><stop stop-color="{fold_1}"/><stop offset=".333" stop-color="{fold_2}"/><stop offset=".667" stop-color="{fold_3}"/><stop offset="1" stop-color="{fold_4}"/></linearGradient>
<linearGradient id="left"><stop stop-color="{left_1}"/><stop offset="1" stop-color="{left_2}"/></linearGradient>
<linearGradient id="right"><stop stop-color="{right_1}"/><stop offset="1" stop-color="{right_2}"/></linearGradient>
<filter id="shadow" color-interpolation-filters="sRGB"><feDropShadow dx="0" dy="3" stdDeviation="4" flood-opacity=".8"/></filter>
</defs>
<rect width="{SIDE}" height="{SIDE}" rx="32" fill="url(#tile)"/>
<rect width="{SIDE}" height="{SIDE}" rx="32" fill="url(#shine)"/>
<path d="M8 79 50 74 71 27 91 107 103 74 152 79V81L110 86 88 135 68 55 56 86 8 81Z" fill="url(#fold)" filter="url(#shadow)"/>
<path d="M8 79 50 74 71 27 68 55 56 86 8 81Z" fill="url(#left)"/>
<path d="M91 107 103 74 152 79V81L110 86 88 135Z" fill="url(#right)"/>
</svg>
"##
    )
}

/// `color` in `accent`'s hue, as vivid beside it as it was beside the emerald. How far its own hue stood from the
/// emerald's fades as the accent turns away: the tile's navy would be olive under a red ribbon.
fn tinted(color: u32, accent: Oklch) -> Oklch {
    let (color, emerald) = (Oklch::from_hex(color), Oklch::from_hex(EMERALD));
    let turn = (accent.h - emerald.h + 180.).rem_euclid(360.) - 180.;
    let near = (1. - turn.abs() / 90.).max(0.);
    Oklch { c: color.c * accent.c / emerald.c, h: accent.h + (color.h - emerald.h) * near, ..color }
}

/// `tinted`, its lightness moved too: as far between the accent and black or white as it was from the emerald.
fn lit(color: u32, accent: Oklch) -> Oklch {
    let (color, emerald) = (tinted(color, accent), Oklch::from_hex(EMERALD).l);
    color.with_l(match color.l < emerald {
        true => color.l * accent.l / emerald,
        false => 1. - (1. - color.l) * (1. - accent.l) / (1. - emerald),
    })
}

fn css(color: Oklch) -> String {
    format!("#{:06X}", color.hex())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_emerald_keeps_the_designed_colors() {
        let svg = svg();
        for color in ["#102B32", "#080F1B", "#1C7666", "#00876C", "#6BFFE1", "#34D399", "#08765B", "#91FFE2", "#09B493"] {
            assert!(svg.contains(color), "{color} in {svg}");
        }
    }

    #[test]
    fn the_ribbon_takes_the_accent_and_the_corners_stay_clear() {
        let pixels = draw(32, 0xFF0000);
        assert_eq!(pixels.len(), 32 * 32 * 4);
        assert_eq!(pixels[3], 0, "a corner is outside the tile");
        assert!(pixels.chunks(4).any(|pixel| pixel[0] > 200));
        assert!(!pixels.chunks(4).any(|pixel| pixel[1] > pixel[0].saturating_add(8)), "nothing green is left");
    }

    #[test]
    fn a_gray_accent_leaves_no_hue() {
        let gray = |pixel: &[u8]| pixel[..3].iter().max().unwrap() - pixel[..3].iter().min().unwrap() < 4;
        assert!(draw(32, 0x808080).chunks(4).filter(|pixel| pixel[3] == 255).all(gray));
    }

    #[test]
    fn the_icon_file_lists_every_size() {
        let file = ico();
        assert_eq!(file[..6], [0, 0, 1, 0, 8, 0]);
        assert_eq!(file[6 + 16 * 7], 0, "256 is written as 0");
    }
}
