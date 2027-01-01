use super::*;
use crate::{
    map::state::tests::{map, pin},
    storage::temp_paths,
};

fn camera(at: [f32; 3]) -> Camera {
    Camera { at, forward: [1., 0., 0.], right: [0., 1., 0.], up: 2, near: 10. }
}

fn bay() -> MapOffer {
    MapOffer { id: Ref::parse("wiki:bay").unwrap(), name: "Bay".into(), thumbnail: None, revision: Some("r1".into()) }
}

struct Wiki;

impl model::Source for Wiki {
    fn id(&self) -> model::SourceId {
        bay().id.source().clone()
    }
}

impl model::Maps for Wiki {
    fn map(&self, _: &MapOffer, _: &Locale) -> BoxStream<'static, Snapshot<Map>> {
        futures::stream::iter([Snapshot::Cached(Some(map()))]).boxed()
    }
}

fn sources() -> Registry {
    let registry = Registry::default();
    registry.add(model::Capabilities { maps: Some(Arc::new(Wiki)), ..Default::default() });
    registry
}

fn point_count(maps: &OwnMaps, game: &GameId, map: &Ref) -> Option<usize> {
    Some(maps.told(game, map)?.places.len())
}

#[test]
fn two_places_tie_a_map_and_a_third_mends_it() {
    let (paths, registry) = (temp_paths(), sources());
    let game = GameId::exe("C:\\game.exe".as_ref());
    let offer = bay();
    let maps = OwnMaps::open(&paths, &registry);
    maps.start_calibration(&game, &offer);
    // A centimetre is a hundred thousandth of the picture: x ahead, y to the right.
    let point = |x: f32, y: f32| Point { x: f64::from(y) / 1e5, y: 1. - f64::from(x) / 1e5 };
    let add = |x: f32, y: f32| maps.add_point(&game, &offer.id, &camera([x, y, 70.]), point(x, y));
    add(10_000., 20_000.);
    add(13_000., 20_000.);
    assert_eq!(point_count(&maps, &game, &offer.id), Some(1), "thirty metres on is the same place");
    assert!(!maps.has_live_map(&game, &registry));
    add(50_000., 40_000.);
    assert_eq!(point_count(&maps, &game, &offer.id), Some(2));
    assert!(maps.has_live_map(&game, &registry));
    assert!(!maps.has_live_map(&game, &Registry::default()));
    let kept = OwnMaps::open(&paths, &registry);
    let frame = || kept.calibration(&game, &offer.id, &map()).unwrap().frame.unwrap();
    let off = || {
        let (at, drawn) = (frame().to_map([90_000., 5_000., 0.]), point(90_000., 5_000.));
        (at.x - drawn.x).hypot(at.y - drawn.y)
    };
    assert!(off() < 1e-9);
    assert_eq!((frame().metre, frame().axes[2]), (100., 2));
    let told = || kept.told(&game, &offer.id).unwrap();
    kept.add_point(&game, &offer.id, &camera([90_000., 5_000., 70.]), point(90_000., 6_000.));
    assert!((off() - 1e-2).abs() < 1e-9, "the marker stays where it was put");
    assert!(!told().loose, "ten metres off in eight hundred");
    let (right, wrong) = (point(50_000., 40_000.), point(50_000., 50_000.));
    kept.move_point(&game, &offer.id, right, wrong);
    assert!(told().loose && told().places[1] == wrong);
    kept.move_point(&game, &offer.id, wrong, right);
    assert!(!told().loose);
    kept.move_point(&game, &offer.id, right, told().places[0]);
    assert!(told().places[1] == right, "two places never share a point");
    let walked = kept.walked(&game, &offer.id, &camera([90_000., 8_000., 900.])).unwrap();
    assert!((walked - 30.).abs() < 1e-3, "across the plane, in metres: {walked}");

    let moved = GameId::parse("store:steam:1@c:\\g").unwrap();
    let world = |game: &GameId| kept.calibration(game, &offer.id, &map()).and_then(|change| change.tied_to);
    let first = world(&game);
    assert!(kept.moved(|from| (*from == game).then(|| moved.clone())));
    assert!(first.is_some() && world(&moved) == first, "its pins still lie in it");
    assert_eq!(kept.calibration_offers(&moved, &registry, true), [MapOffer { revision: None, ..offer.clone() }]);
    kept.untie(&moved, &offer.id);
    assert_eq!(point_count(&kept, &moved, &offer.id), None);
    kept.start_calibration(&moved, &offer);
    assert_eq!(world(&moved), first);
}

#[test]
fn replacing_both_sample_points_keeps_the_synced_tab_but_not_the_live_map() {
    let (a, b, registry) = (temp_paths(), temp_paths(), sources());
    let (game, offer) = (GameId::parse("test:1").unwrap(), bay());
    let first = OwnMaps::open(&a, &registry);
    first.start_calibration(&game, &offer);
    for (x, at) in [(0., 0.1), (10_000., 0.3)] {
        first.add_point(&game, &offer.id, &camera([x, 0., 0.]), Point { x: at, y: 0.5 });
    }
    let second = OwnMaps::open(&b, &registry);
    second.merge(&[first.document()]).unwrap();
    let tabs = second.calibration_offers(&game, &registry, true);
    assert_eq!(tabs.len(), 1);
    second.add_point(&game, &offer.id, &camera([5_000., 0., 0.]), Point { x: 0.2, y: 0.5 });
    assert_eq!(point_count(&second, &game, &offer.id), Some(1));
    assert!(second.calibration_offers(&game, &registry, true).is_empty());
    assert_eq!(second.calibration_offers(&game, &registry, false), tabs);
    let mut stream = second.load(&registry, Some(&game), &tabs[0], &Locale::new("en"));
    let Some(Snapshot::Cached(Some(copy))) = futures::executor::block_on(stream.next()) else { panic!("no cached map") };
    assert!(copy.frame.is_none() && copy.tied_to.as_deref() == Some("test:1|"));
}

#[test]
fn picked_games_match_only_with_one_local_and_one_saved_owner() {
    let (paths, other, offer) = (temp_paths(), temp_paths(), bay());
    let [a, b, moved] =
        [r"C:\Alpha\Windows\Game.exe", r"C:\Beta\Windows\Game.exe", r"D:\Alpha\Windows\Game.exe"].map(|path| GameId::exe(path.as_ref()));
    let maps = OwnMaps::open(&paths, &sources());
    maps.set_picks([&a, &b].into_iter());
    let cave = maps.create(&a, "Cave");
    maps.start_calibration(&a, &offer);
    assert!(maps.of(&b).is_empty());
    maps.untie(&b, &offer.id);
    assert_eq!(point_count(&maps, &a, &offer.id), Some(0));
    let remote = OwnMaps::open(&other, &sources());
    remote.set_picks([&moved].into_iter());
    remote.merge(&[maps.document()]).unwrap();
    assert_eq!(remote.of(&moved)[0].id, cave);
    remote.add_point(&moved, &offer.id, &camera([0.; 3]), Point { x: 0.1, y: 0.2 });
    maps.merge(&[remote.document()]).unwrap();
    assert_eq!(point_count(&maps, &a, &offer.id), Some(1));
    maps.start_calibration(&b, &offer);
    let tag = |game| maps.calibration(game, &offer.id, &map()).unwrap().tied_to.unwrap();
    assert_ne!(tag(&a), tag(&b));
    assert!(!tag(&a).contains('\\'));
    remote.merge(&[maps.document()]).unwrap();
    assert!(remote.of(&moved).is_empty());
    assert_eq!(point_count(&remote, &moved, &offer.id), None);
    assert_eq!(point_count(&maps, &a, &offer.id), Some(1));
    maps.untie(&b, &offer.id);
    maps.set_picks([&b].into_iter());
    assert_eq!(point_count(&maps, &b, &offer.id), None, "a tombstone still identifies its owner");
}

#[test]
fn forgetting_a_local_pick_never_assigns_its_maps_to_a_namesake() {
    let (paths, registry) = (temp_paths(), sources());
    let [a, b] = [r"C:\One\Alpha\Game.exe", r"D:\Two\Alpha\Game.exe"].map(|path| GameId::exe(path.as_ref()));
    let local = OwnMaps::open(&paths, &registry);
    local.set_picks([&a, &b].into_iter());
    local.create(&a, "Cave");
    local.start_calibration(&a, &bay());
    local.set_picks([&b].into_iter());
    assert!(local.of(&b).is_empty());
    let reopened = OwnMaps::open(&paths, &registry);
    reopened.set_picks([&b].into_iter());
    assert_eq!(point_count(&reopened, &b, &bay().id), None);

    let remote = OwnMaps::open(&temp_paths(), &sources());
    remote.set_picks([&b].into_iter());
    remote.merge(&[local.document()]).unwrap();
    assert_eq!(point_count(&remote, &b, &bay().id), Some(0));
    let new = remote.create(&b, "Mine");
    assert_eq!(remote.of(&b).len(), 2);
    remote.set_picks([&a, &b].into_iter());
    assert_eq!(remote.of(&b)[0].id, new);
    assert_eq!(remote.of(&a).len(), 1);
    assert_eq!(point_count(&remote, &b, &bay().id), None);
}

#[test]
fn forgetting_a_pick_before_its_first_sync_does_not_transfer_a_late_tie() {
    let (paths, registry) = (temp_paths(), sources());
    let [a, b] = [r"C:\One\Alpha\Game.exe", r"D:\Two\Alpha\Game.exe"].map(|path| GameId::exe(path.as_ref()));
    let local = OwnMaps::open(&paths, &registry);
    local.set_picks([&a, &b].into_iter());
    local.set_picks([&b].into_iter());
    assert!(local.document().is_empty());
    let remote = OwnMaps::open(&temp_paths(), &sources());
    remote.start_calibration(&a, &bay());
    let local = OwnMaps::open(&paths, &registry);
    local.set_picks([&b].into_iter());
    local.merge(&[remote.document()]).unwrap();
    assert_eq!(point_count(&local, &b, &bay().id), None);
    assert_eq!(point_count(&local, &a, &bay().id), Some(0));
}

#[test]
fn old_calibrations_keep_the_position_tags_their_pins_used() {
    let maps = OwnMaps::open(&temp_paths(), &sources());
    for (path, expected) in [(r"C:\Games\Alpha\Game.exe", r"alpha\game.exe|"), (r"C:\game.exe", r"exe:c:\game.exe|")] {
        let game = GameId::exe(path.as_ref());
        maps.start_calibration(&game, &bay());
        let mut tie = maps.file.lock().ties.last().unwrap().clone();
        tie.tied_to.clear();
        tie.reset_id();
        assert_eq!(tie.tied_to, expected);
    }
}

#[test]
fn two_games_tie_one_map_each_for_itself() {
    let (paths, registry) = (temp_paths(), Registry::default());
    let [a, b] = ["wand:1", "wand:2"].map(|game| GameId::parse(game).unwrap());
    let offer = bay();
    let maps = OwnMaps::open(&paths, &registry);
    for (game, far) in [(&a, 20_000.), (&b, 90_000.)] {
        maps.start_calibration(game, &offer);
        maps.add_point(game, &offer.id, &camera([0.; 3]), Point { x: 0.1, y: 0.1 });
        maps.add_point(game, &offer.id, &camera([far, 0., 0.]), Point { x: 0.6, y: 0.1 });
    }
    let mut shown = map();
    maps.calibration(&a, &offer.id, &shown).unwrap().apply(&mut shown);
    let first = shown.frame.clone().unwrap();
    assert_eq!(shown.tied_to.as_deref(), Some("wand:1|"));
    assert!(maps.calibration(&a, &offer.id, &shown).is_none());
    maps.calibration(&b, &offer.id, &shown).unwrap().apply(&mut shown);
    assert_ne!(shown.frame.as_ref(), Some(&first));
    assert_eq!(shown.tied_to.as_deref(), Some("wand:2|"));
    maps.untie(&b, &offer.id);
    maps.calibration(&b, &offer.id, &shown).unwrap().apply(&mut shown);
    assert!(shown.untied() && shown.tied_to.is_none());
    assert_eq!(maps.calibration(&a, &offer.id, &shown).unwrap().frame, Some(first));
}

#[test]
fn a_source_frame_or_position_always_wins_over_a_user_tie() {
    let (paths, game, offer) = (temp_paths(), GameId::parse("wand:1").unwrap(), bay());
    let maps = OwnMaps::open(&paths, &Registry::default());
    maps.start_calibration(&game, &offer);
    let mut source = map();
    let mut positioned = pin("a");
    positioned.position = Some([1.; 3]);
    source.pins.push(positioned);
    assert!(maps.calibration(&game, &offer.id, &source).is_none());
    source.pins.clear();
    source.frame = Some(Frame::straight([0, 1, 2], Point { x: 0., y: 0. }, (1., 1.)));
    for places in [Places::Trainer, Places::Camera] {
        source.places = places;
        assert!(maps.calibration(&game, &offer.id, &source).is_none());
    }
    maps.untie(&game, &offer.id);
    assert!(maps.calibration(&game, &offer.id, &source).is_none());
}
