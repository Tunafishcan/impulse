//! The canvas's layers, hidden while a shot of the game is taken and shown again after it.

use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
};

use model::{Layers, Rect, Texture};

use super::LAYERS;

/// A canvas's layers hidden while shots of the game are taken (`shots`); each running mirror's last frame shows its
/// layer again after the last.
pub(in crate::overlay) struct Veil {
    pub layers: Weak<dyn Layers>,
    pub shots: Cell<u32>,
    pub mirrors: RefCell<[Weak<Mirrored>; LAYERS.len()]>,
}

/// A shot of the game under way: its canvas's layers show again once the last is dropped, whatever ended it.
pub(in crate::overlay) struct Veiled(pub Rc<Veil>);

impl Drop for Veiled {
    fn drop(&mut self) {
        let Veiled(veil) = self;
        veil.shots.set(veil.shots.get() - 1);
        if veil.shots.get() == 0 {
            for mirror in veil.mirrors.borrow().iter().filter_map(Weak::upgrade) {
                mirror.show();
            }
        }
    }
}

/// The frame and its first-show callback live exactly as long as the active mirror.
pub(in crate::overlay) struct Mirrored {
    layer: u32,
    veil: Rc<Veil>,
    pub at: Cell<(i32, i32)>,
    pub last: Cell<Option<Texture>>,
    previous: Option<((i32, i32), Texture)>,
    first: Cell<Option<Box<dyn FnOnce()>>>,
}

impl Mirrored {
    pub fn new(veil: &Rc<Veil>, layer: u32, at: (i32, i32), first: impl FnOnce() + 'static) -> Rc<Self> {
        // A shot may end after a repack starts but before the first replacement draw.
        let previous = veil.mirrors.borrow()[layer as usize].upgrade().and_then(|old| old.frame());
        let mirror = Rc::new(Self {
            layer,
            veil: veil.clone(),
            at: Cell::new(at),
            last: Cell::new(None),
            previous,
            first: Cell::new(Some(Box::new(first))),
        });
        veil.mirrors.borrow_mut()[layer as usize] = Rc::downgrade(&mirror);
        mirror
    }

    fn frame(&self) -> Option<((i32, i32), Texture)> {
        self.last.get().map(|texture| (self.at.get(), texture)).or(self.previous)
    }

    pub fn show(&self) {
        if self.veil.shots.get() != 0 || !std::ptr::eq(self.veil.mirrors.borrow()[self.layer as usize].as_ptr(), self) {
            return;
        }
        let (Some(layers), Some(((x, y), frame))) = (self.veil.layers.upgrade(), self.frame()) else { return };
        layers.show(self.layer, Rect { x, y, width: frame.width, height: frame.height }, frame);
        if self.last.get().is_some()
            && let Some(first) = self.first.take()
        {
            first();
        }
    }
}
