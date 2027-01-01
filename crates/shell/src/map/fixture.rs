//! A map and pins the tests here share.

use model::{Category, Frame, Group, Map, Pin, Places, Point};

pub fn blank() -> Map {
    let group = Group { id: "g".into(), name: String::new(), icon: None };
    Map {
        tile_sets: vec![],
        background: 0,
        categories: vec![Category { id: "c".into(), name: String::new(), color: 0, shown: true, groups: vec![group] }],
        pins: vec![],
        regions: vec![],
        labels: vec![],
        frame: Some(Frame::straight([0, 2, 1], Point { x: 0., y: 0. }, (1., 1.))),
        places: Places::Trainer,
        tied_to: None,
        teleport: false,
        unfinished: false,
    }
}

pub fn pin(x: f64, y: f64) -> Pin {
    Pin {
        id: String::new(),
        at: Point { x, y },
        name: String::new(),
        description: String::new(),
        group: (0, 0),
        image: None,
        video: None,
        position: None,
        level: None,
    }
}
