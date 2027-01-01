//! A game's interactive map: tiles, pins and how the game's coordinates lie on it.

use crate::{Frame, Ref, Text};

/// A map a source has for a game, before it is opened.
#[derive(Clone, Debug, PartialEq)]
pub struct MapOffer {
    pub id: Ref,
    pub name: String,
    pub thumbnail: Option<String>,
    /// Changes whenever the map does.
    pub revision: Option<String>,
}

/// A point of the unit square the whole tile pyramid covers; y grows down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[derive(Clone)]
pub struct Map {
    /// Never empty: the first shows until the user chooses another.
    pub tile_sets: Vec<TileSet>,
    /// RGB behind the tiles.
    pub background: u32,
    pub categories: Vec<Category>,
    pub pins: Vec<Pin>,
    pub regions: Vec<Region>,
    pub labels: Vec<Label>,
    pub places: Places,
    /// `None`: the map cannot place the player.
    pub frame: Option<Frame>,
    /// Whose camera the user tied it by, the same on every PC. `None`: nobody had to, its positions are those of its one game.
    pub tied_to: Option<String>,
    /// The trainer moves the player to a pin's `position`; to a plane point only with a `frame`.
    pub teleport: bool,
    /// Still being worked on: pins may be missing or move.
    pub unfinished: bool,
}

impl Map {
    /// It places the player, now or once the game's camera is found.
    pub fn finds_player(&self) -> bool {
        self.frame.is_some() || self.places == Places::Camera
    }

    /// Nothing says where in the game any of it is.
    pub fn untied(&self) -> bool {
        !self.finds_player() && self.pins.iter().all(|pin| pin.position.is_none())
    }

    /// The tile set `chosen`, else the first, with its index.
    pub fn tile_set(&self, chosen: Option<&str>) -> (usize, &TileSet) {
        let index = chosen.and_then(|id| self.tile_sets.iter().position(|set| set.id == id)).unwrap_or(0);
        (index, &self.tile_sets[index])
    }
}

/// Whose coordinates the map's `frame` and `position`s are in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Places {
    /// The trainer's; the game's camera may tell them otherwise.
    Trainer,
    Camera,
}

/// One look of the map's ground: satellite, drawn, a season.
#[derive(Clone, Debug, PartialEq)]
pub struct TileSet {
    /// Stable across revisions: the user's choice refers to it.
    pub id: String,
    pub name: Text,
    pub tiles: Tiles,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Tiles {
    /// A URL with `{z}`, `{x}` and `{y}`; `None`: no picture, a grid as deep as the levels say.
    pub template: Option<String>,
    /// Rows count from the bottom.
    pub flipped: bool,
    /// Pixels along a tile's side.
    pub size: u32,
    /// `min_zoom <= max_zoom <= MAX_ZOOM`.
    pub min_zoom: u8,
    pub max_zoom: u8,
    /// The part of the plane the tiles cover, top left and bottom right, the bottom right edges excluded;
    /// `None`: all of it.
    pub bounds: Option<[Point; 2]>,
}

impl Tiles {
    /// The deepest level a map may have: a level's columns, and two levels under it, count in a `u32`.
    pub const MAX_ZOOM: u8 = 24;

    /// `column` and `row` count from the top left, below `2^zoom`.
    pub fn url(&self, zoom: u8, column: u32, row: u32) -> String {
        let row = if self.flipped { (1u32 << zoom) - 1 - row } else { row };
        let template = self.template.as_deref().unwrap_or_default();
        template.replace("{z}", &zoom.to_string()).replace("{x}", &column.to_string()).replace("{y}", &row.to_string())
    }

    /// Whether the tile is one to ask for: its level is served and it meets the bounds.
    pub fn covers(&self, zoom: u8, column: u32, row: u32) -> bool {
        let count = f64::from(1u32 << zoom);
        let meets = |[low, high]: [Point; 2]| {
            let (left, top) = (f64::from(column) / count, f64::from(row) / count);
            left < high.x && left + 1. / count > low.x && top < high.y && top + 1. / count > low.y
        };
        self.template.is_some() && (self.min_zoom..=self.max_zoom).contains(&zoom) && self.bounds.is_none_or(meets)
    }
}

#[derive(Clone)]
pub struct Category {
    /// Stable across revisions; empty when the source gives none, and then no group of the user's goes in it.
    pub id: String,
    pub name: String,
    pub color: u32,
    /// Whether its pins show before the user chooses.
    pub shown: bool,
    pub groups: Vec<Group>,
}

#[derive(Clone)]
pub struct Group {
    /// Stable across revisions of the map.
    pub id: String,
    pub name: String,
    pub icon: Option<Icon>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Icon {
    /// Tinted to read on its marker.
    Glyph(Glyph),
    /// Drawn as it is over the marker's head (selected: its shape in the mark's ink): a symbol, never a whole pin.
    /// The whole picture, or a cell of a sheet of icons (left, top, width, height in its pixels).
    Image { url: String, cell: Option<[u32; 4]> },
}

/// An icon's outline: SVG path data fitted and centered in the unit square, y down.
#[derive(Clone, Debug, PartialEq)]
pub struct Glyph {
    pub path: String,
}

/// Where a pin lies against the ground the map shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Level {
    Above,
    Below,
}

/// How a description links to another pin of its map: this, then the pin's id.
pub const PIN_LINK: &str = "pin:";

/// A picture's URLs: one sized for a card, one to see it whole.
#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    pub preview: String,
    pub full: String,
}

#[derive(Clone)]
pub struct Pin {
    /// Stable across revisions of the map.
    pub id: String,
    pub at: Point,
    pub name: String,
    /// Markdown; it links to other pins of the map with `PIN_LINK`.
    pub description: String,
    /// Indexes of its category and of the group in it.
    pub group: (usize, usize),
    pub image: Option<Picture>,
    pub video: Option<String>,
    /// Where it is in the game's own coordinates.
    pub position: Option<[f64; 3]>,
    pub level: Option<Level>,
}

#[derive(Clone)]
pub struct Region {
    /// Stable across revisions: the user's state refers to it.
    pub id: String,
    pub name: String,
    pub color: u32,
    pub thickness: f32,
    /// One outer ring per polygon.
    pub outlines: Vec<Vec<Point>>,
    /// The zoom levels it shows at, inclusive.
    pub zoom: (f32, f32),
}

#[derive(Clone)]
pub struct Label {
    pub text: String,
    pub color: u32,
    pub size: f32,
    pub at: Point,
    pub zoom: (f32, f32),
}

/// What the user's account at a map's source keeps of it.
#[derive(Debug, Default)]
pub struct AccountMap {
    /// Ids of the map's pins found.
    pub found: Vec<String>,
    pub pins: Vec<AccountPin>,
}

/// A pin of the user's own, kept in their account; `at` or `position` places it.
#[derive(Debug)]
pub struct AccountPin {
    /// Unique at the source, whoever's account it is in.
    pub id: String,
    pub at: Option<Point>,
    /// In the game's own coordinates.
    pub position: Option<[f64; 3]>,
    pub name: String,
    pub description: String,
    pub color: Option<u32>,
    pub found: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tile_urls_follow_the_template_and_the_row_order() {
        let mut tiles = Tiles {
            template: Some("https://cdn/{z}/{y}/{x}.webp".into()),
            flipped: false,
            size: 256,
            min_zoom: 0,
            max_zoom: 8,
            bounds: None,
        };
        assert_eq!(tiles.url(3, 5, 1), "https://cdn/3/1/5.webp");
        tiles.flipped = true;
        assert_eq!(tiles.url(3, 5, 1), "https://cdn/3/6/5.webp");
        assert_eq!(tiles.url(0, 0, 0), "https://cdn/0/0/0.webp");
    }

    #[test]
    fn tiles_are_asked_within_the_levels_and_the_bounds() {
        let at = |x, y| Point { x, y };
        let bounds = Some([at(0.25, 0.5), at(0.5, 0.75)]);
        let tiles = Tiles { template: Some(String::new()), flipped: false, size: 256, min_zoom: 1, max_zoom: 3, bounds };
        assert!(!tiles.covers(0, 0, 0) && !tiles.covers(4, 5, 9), "levels the provider does not serve");
        assert!(tiles.covers(1, 0, 1) && tiles.covers(2, 1, 2));
        // The right and bottom edges are outside.
        assert!(!tiles.covers(2, 2, 2) && !tiles.covers(2, 1, 3) && !tiles.covers(2, 0, 2));
        assert!(!Tiles { template: None, ..tiles }.covers(1, 0, 1), "a grid");
        assert!(Tiles { bounds: None, ..tiles }.covers(3, 7, 0));
    }

    #[test]
    fn an_unknown_tile_set_falls_back_to_the_first() {
        let set = |id: &str| TileSet {
            id: id.into(),
            name: Text::Plain(id.into()),
            tiles: Tiles { template: None, flipped: false, size: 256, min_zoom: 0, max_zoom: 0, bounds: None },
        };
        let map = Map {
            tile_sets: vec![set("sat"), set("drawn")],
            background: 0,
            categories: Vec::new(),
            pins: Vec::new(),
            regions: Vec::new(),
            labels: Vec::new(),
            places: Places::Trainer,
            frame: None,
            tied_to: None,
            teleport: false,
            unfinished: false,
        };
        assert_eq!(map.tile_set(Some("drawn")).0, 1);
        assert_eq!((map.tile_set(Some("gone")).0, map.tile_set(None).0), (0, 0));
    }
}
