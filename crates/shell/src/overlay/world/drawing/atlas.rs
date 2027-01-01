//! The picture the marks in the world are cut from. What goes in stays where it is: a mark on the screen may show it.

use std::sync::Arc;

use gpui_kit::{ImageId, RenderImage, SharedString};
use model::Sprite;
use rustc_hash::FxHashMap as HashMap;

/// All of it goes into the game with each new part, so it begins low and grows.
const LOWEST: u32 = 256;
const TALLEST: u32 = 2048;
/// The game's sampler reaches a pixel beyond a part.
const GAP: u32 = 1;

#[derive(PartialEq, Eq, Hash)]
pub(super) enum Key {
    Image(ImageId),
    /// The ways a moved pin goes, by their keys.
    Road([Option<SharedString>; 6]),
    /// What to hold for the keys.
    Hold(SharedString),
}

#[derive(Clone, Copy)]
pub(super) struct Part {
    pub corner: [u16; 2],
    pub size: [u16; 2],
}

impl Part {
    /// Without what goes under its neighbours on the left and on the right.
    pub fn without(self, overlap: u16) -> Self {
        let ([left, top], [width, height]) = (self.corner, self.size);
        Self { corner: [left + overlap, top], size: [width - 2 * overlap, height] }
    }

    /// `anchor`: what of it lies on the place.
    pub fn sprite(self, anchor: [i16; 2]) -> Sprite {
        Sprite { corner: self.corner, size: self.size, anchor }
    }
}

pub(super) struct Atlas {
    pub size: (u32, u32),
    bgra: Vec<u8>,
    parts: HashMap<Key, Option<Part>>,
    // The next part's place in the row under way, and the row's height.
    at: (u32, u32),
    tall: u32,
    changed: bool,
    /// Something had no room.
    pub full: bool,
}

impl Atlas {
    /// Room for a hundred pins drawn `scale` times their size.
    pub fn new(scale: f32) -> Self {
        let size = (if scale > 1.5 { 2048 } else { 1024 }, LOWEST);
        let bgra = vec![0; (size.0 * size.1 * 4) as usize];
        Self { size, bgra, parts: HashMap::default(), at: (GAP, GAP), tall: 0, changed: false, full: false }
    }

    pub fn part(&mut self, key: Key, image: impl FnOnce() -> Option<Arc<RenderImage>>) -> Option<Part> {
        if let Some(part) = self.parts.get(&key) {
            return *part;
        }
        let part = image().and_then(|image| self.put(&image));
        self.parts.insert(key, part);
        part
    }

    pub fn image(&mut self, image: Arc<RenderImage>) -> Option<Part> {
        self.part(Key::Image(image.id), || Some(image))
    }

    /// All of it, when a part came since.
    pub fn fresh(&mut self) -> Option<Vec<u8>> {
        std::mem::take(&mut self.changed).then(|| self.bgra.clone())
    }

    fn put(&mut self, image: &RenderImage) -> Option<Part> {
        let (width, height) = (image.size(0).width.0 as u32, image.size(0).height.0 as u32);
        if self.at.0 + width + GAP > self.size.0 {
            (self.at, self.tall) = ((GAP, self.at.1 + self.tall + GAP), 0);
        }
        let (left, top) = self.at;
        let bottom = top + height + GAP;
        if left + width + GAP > self.size.0 || bottom > TALLEST {
            self.full = true;
            return None;
        }
        if bottom > self.size.1 {
            self.size.1 = bottom.next_power_of_two();
            self.bgra.resize((self.size.0 * self.size.1 * 4) as usize, 0);
        }
        for (row, line) in image.as_bytes(0)?.chunks_exact(width as usize * 4).enumerate() {
            let from = ((top as usize + row) * self.size.0 as usize + left as usize) * 4;
            for (to, texel) in self.bgra[from..].as_chunks_mut::<4>().0.iter_mut().zip(line.as_chunks::<4>().0) {
                *to = premultiplied(*texel);
            }
        }
        (self.at.0, self.tall, self.changed) = (left + width + GAP, self.tall.max(height), true);
        Some(Part { corner: [left as u16, top as u16], size: [width as u16, height as u16] })
    }
}

fn premultiplied([blue, green, red, alpha]: [u8; 4]) -> [u8; 4] {
    let part = |color: u8| (u16::from(color) * u16::from(alpha) / 255) as u8;
    [part(blue), part(green), part(red), alpha]
}

#[cfg(test)]
mod tests {
    use image::{Frame, Rgba, RgbaImage};

    use super::*;

    fn image(width: u32, height: u32, color: [u8; 4]) -> Arc<RenderImage> {
        Arc::new(RenderImage::new([Frame::new(RgbaImage::from_pixel(width, height, Rgba(color)))]))
    }

    #[test]
    fn parts_never_touch_and_keep_their_place() {
        let mut atlas = Atlas::new(1.);
        let mut put = |name: &'static str, width| atlas.part(Key::Hold(name.into()), || Some(image(width, 20, [255, 100, 0, 51])));
        let parts = [put("a", 600), put("b", 600), put("c", 300)].map(Option::unwrap);
        assert_eq!(parts.map(|part| part.corner), [[1, 1], [1, 22], [602, 22]]);
        assert_eq!(put("a", 7).unwrap().corner, [1, 1], "made once");
        let bgra = atlas.fresh().unwrap();
        let texel = |x: usize, y: usize| &bgra[(y * 1024 + x) * 4..][..4];
        assert_eq!((texel(1, 1), texel(600, 20)), (&[51, 20, 0, 51][..], &[51, 20, 0, 51][..]));
        assert!([(0, 1), (601, 1), (1, 21), (601, 30)].into_iter().all(|(x, y)| texel(x, y) == [0; 4]));
        assert!(atlas.fresh().is_none());
    }

    #[test]
    fn it_grows_under_what_is_in_it() {
        let mut atlas = Atlas::new(1.);
        let mut put =
            |name: &'static str, height| atlas.part(Key::Hold(name.into()), || Some(image(1000, height, [255; 4]))).unwrap().corner;
        assert_eq!([put("a", 200), put("b", 400)], [[1, 1], [1, 202]]);
        let bgra = atlas.fresh().unwrap();
        assert_eq!((atlas.size, bgra.len()), ((1024, 1024), 1024 * 1024 * 4));
        assert_eq!([1, 200, 201, 202, 601, 602].map(|y| bgra[(y * 1024 + 1) * 4]), [255, 255, 0, 255, 255, 0]);
    }

    #[test]
    fn what_has_no_room_is_told() {
        let mut atlas = Atlas::new(1.);
        assert!(atlas.part(Key::Hold("a".into()), || Some(image(1000, 2000, [0; 4]))).is_some() && !atlas.full);
        assert!(atlas.part(Key::Hold("b".into()), || Some(image(100, 100, [0; 4]))).is_none() && atlas.full);
    }
}
