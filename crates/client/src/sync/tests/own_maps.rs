use super::*;
use crate::{library::GameId, map::state::Link};

#[test]
fn a_map_the_user_made_reaches_their_other_pc_and_is_written_once() {
    let (cloud, game) = (Fake::default(), GameId::parse("wand:1").unwrap());
    let (mut a, mut b) = (Pc::new(), Pc::new());
    a.own.create(&game, "Cave");
    for pc in [&mut a, &mut b] {
        assert_eq!(pc.round(&cloud).unwrap(), Report::default());
    }
    assert_eq!(b.own.of(&game), a.own.of(&game));
    let puts = cloud.puts.load(Ordering::Relaxed);
    assert!(a.round(&cloud).is_ok() && b.round(&cloud).is_ok());
    assert_eq!((puts, cloud.puts.load(Ordering::Relaxed)), (2, 2));
}

fn offline_pin(pc: &Pc, map: &Ref, photo: &[u8]) {
    let mut saved = pc.state(map);
    let category = saved.add_category("Camp".into(), 0);
    let group = saved.add_group("Water".into(), Link::Own(category.to_string()), None, None);
    let pin = saved.add_pin(Point { x: 0.1, y: 0.2 }, None, "Spring".into(), Some(Link::Own(group.to_string())));
    saved.edit_pin(&pin, PinEdit::AddMedia(crate::map::media::keep(&pc.paths.map_media(), photo).unwrap()));
    saved.toggle_found("p");
    saved.flush();
}

#[test]
fn a_full_store_can_reclaim_expired_media_when_definitions_do_not_fit() {
    let (cloud, mut pc) = (Fake::default(), Pc::new());
    let mut saved = pc.state(&Ref::parse("test:published").unwrap());
    saved.toggle_found("p");
    saved.flush();
    let photo = b"\xFF\xD8\xFF expired";
    let name = crate::map::media::keep(&pc.paths.map_media(), photo).unwrap();
    block_on(cloud.put(&format!("f-{name}"), photo.to_vec(), None)).unwrap();
    pc.round(&cloud).unwrap();
    assert_eq!(pc.cursor.unnamed.len(), 1);
    pc.cursor.get_mut().unnamed.values_mut().for_each(|since| *since -= files::GRACE_MS);

    pc.own.create(&GameId::parse("test:1").unwrap(), "Cave");
    *cloud.full.lock() = true;
    assert_eq!(pc.round(&cloud).unwrap_err().kind, FailureKind::Full);
    assert!(cloud.objects.lock().iter().all(|(object, _)| bundle::KIND.is_name(&object.name)));
    *cloud.full.lock() = false;
    pc.round(&cloud).unwrap();
    assert_eq!(cloud.objects.lock().len(), 2);
}

#[test]
fn a_full_store_still_delivers_photos_of_incoming_pins() {
    let (cloud, mut a, mut b) = (Fake::default(), Pc::new(), Pc::new());
    a.media = true;
    b.media = true;
    let photo = b"\xFF\xD8\xFF delivered";
    let map = a.own.create(&GameId::parse("test:1").unwrap(), "Cave");
    offline_pin(&a, &map, photo);
    let name = crate::map::media::keep(&a.paths.map_media(), photo).unwrap();
    assert_eq!(a.round(&cloud).unwrap().sent, 1);
    *cloud.full.lock() = true;
    assert_eq!(b.round(&cloud).unwrap_err().kind, FailureKind::Full);
    assert_eq!(fs::read(b.paths.map_media().join(name)).unwrap(), photo);
}

#[test]
fn a_full_store_keeps_the_last_published_pins_until_the_map_deletion_fits() {
    let (cloud, mut pc) = (Fake::default(), Pc::new());
    pc.media = true;
    let map = pc.own.create(&GameId::parse("test:1").unwrap(), "Cave");
    offline_pin(&pc, &map, b"\xFF\xD8\xFF photo");
    assert_eq!(pc.round(&cloud).unwrap().sent, 1);
    let puts = cloud.puts.load(Ordering::Relaxed);
    assert!(pc.own.delete(&map));
    *cloud.full.lock() = true;
    assert_eq!(pc.round(&cloud).unwrap_err().kind, FailureKind::Full);
    assert_eq!(cloud.puts.load(Ordering::Relaxed), puts);
    assert!(pc.cursor.unnamed.is_empty());
    *cloud.full.lock() = false;
    assert_eq!(pc.round(&cloud).unwrap().pushed, 1);
    assert_eq!(pc.cursor.unnamed.len(), 1);
}

#[test]
fn a_newer_definition_of_this_pc_defers_its_pin_changes() {
    let (cloud, mut pc) = (Fake::default(), Pc::new());
    let map = pc.own.create(&GameId::parse("test:1").unwrap(), "Cave");
    offline_pin(&pc, &map, b"\xFF\xD8\xFF photo");
    let own = OWN_MAPS.kind.name(&pc.cursor.device);
    block_on(cloud.put(&own, br#"{"v":99}"#.to_vec(), None)).unwrap();
    assert_eq!(pc.round(&cloud).unwrap(), Report { newer: 1, ..Report::default() });
    assert_eq!(cloud.objects.lock().len(), 1);
}

#[test]
fn a_failed_definition_save_defers_the_map_bundle() {
    let (cloud, mut a, mut b) = (Fake::default(), Pc::new(), Pc::new());
    let map = a.own.create(&GameId::parse("test:1").unwrap(), "Cave");
    offline_pin(&a, &map, b"\xFF\xD8\xFF photo");
    a.round(&cloud).unwrap();

    let blocked = b.paths.own_maps();
    fs::create_dir(&blocked).unwrap();
    assert_eq!(b.round(&cloud).unwrap(), Report { failed: 1, ..Report::default() });
    assert!(!state::kept(&b.paths, &map));
    fs::remove_dir(blocked).unwrap();
    assert_eq!(b.round(&cloud).unwrap().merged, 1);
    assert!(state::kept(&b.paths, &map));
}

#[test]
fn a_deleted_map_retires_local_and_late_pins_before_their_media_moves() {
    let (cloud, game) = (Fake::default(), GameId::parse("wand:1").unwrap());
    let (mut a, mut b, mut c) = (Pc::new(), Pc::new(), Pc::new());
    (b.media, c.media) = (true, true);
    let map = a.own.create(&game, "Cave");
    a.round(&cloud).unwrap();
    b.round(&cloud).unwrap();
    offline_pin(&b, &map, b"\xFF\xD8\xFF local");
    offline_pin(&c, &map, b"\xFF\xD8\xFF late");
    assert!(a.own.delete(&map));
    a.round(&cloud).unwrap();
    assert_eq!(b.round(&cloud).unwrap(), Report { pushed: 1, ..Report::default() });
    assert!(!state::kept(&b.paths, &map));

    // C's data travelled before the definition reached it. Its bundle lands after the delete.
    let late = Fake::default();
    assert_eq!(c.round(&late).unwrap().sent, 1);
    for (object, bytes) in late.objects.lock().iter() {
        block_on(cloud.put(&object.name, bytes.clone(), None)).unwrap();
    }
    let busy = state::claim(&map).unwrap();
    assert_eq!(b.round(&cloud).unwrap().failed, 1);
    assert!(b.cursor.unnamed.is_empty());
    drop(busy);
    assert_eq!(b.round(&cloud).unwrap(), Report { merged: 1, pushed: 1, ..Report::default() });
    assert!(!state::kept(&b.paths, &map));
    let document: serde_json::Value = serde_json::from_slice(&b.bytes(&map)).unwrap();
    for kind in ["pins", "groups", "categories"] {
        let records = document["mine"][kind].as_array().unwrap();
        assert_eq!(records.len(), 2);
        assert!(records.iter().all(|record| record["deleted"] == true));
    }
    assert_eq!(b.cursor.unnamed.len(), 1);
    assert!(b.stored.files > 0);
    b.cursor.get_mut().unnamed.values_mut().for_each(|since| *since -= files::GRACE_MS);
    b.round(&cloud).unwrap();
    assert_eq!(b.stored.files, 0);
    a.round(&cloud).unwrap();
    assert_eq!(a.bytes(&map), b.bytes(&map));
}

#[test]
fn a_definition_whose_save_failed_is_not_sent_until_it_is_on_disk() {
    let (cloud, mut pc, game) = (Fake::default(), Pc::new(), GameId::parse("test:1").unwrap());
    let blocked = pc.paths.own_maps();
    fs::create_dir(&blocked).unwrap();
    pc.own.create(&game, "Cave");
    assert_eq!(pc.round(&cloud).unwrap(), Report { failed: 1, ..Report::default() });
    assert!(!cloud.objects.lock().iter().any(|(object, _)| OWN_MAPS.kind.is_name(&object.name)));

    fs::remove_dir(blocked).unwrap();
    assert_eq!(pc.round(&cloud).unwrap(), Report::default());
    assert!(cloud.objects.lock().iter().any(|(object, _)| OWN_MAPS.kind.is_name(&object.name)));
    let reopened = OwnMaps::open(&pc.paths, &Registry::default());
    assert_eq!(reopened.of(&game).into_iter().map(|offer| offer.name).collect::<Vec<_>>(), ["Cave"]);
}

#[test]
fn two_readable_documents_cannot_publish_an_oversized_merge() {
    let (cloud, mut pc, other) = (Fake::default(), Pc::new(), Pc::new());
    let game = GameId::parse("test:1").unwrap();
    let name = "x".repeat(OWN_MAPS.kind.most as usize / 2);
    let map = pc.own.create(&game, &name);
    other.own.create(&game, &name);
    let deleted = pc.own.create(&game, "Cave");
    offline_pin(&pc, &deleted, b"\xFF\xD8\xFF photo");
    pc.round(&cloud).unwrap();
    let bundle = pc.cursor.written.clone();
    assert!(pc.own.delete(&deleted));
    let stored = || cloud.objects.lock().iter().find(|(object, _)| OWN_MAPS.kind.is_name(&object.name)).unwrap().1.clone();
    let (before, written) = (stored(), pc.cursor.own_written.clone());

    let incoming = other.own.document();
    assert!(incoming.len() as u64 <= OWN_MAPS.kind.most);
    block_on(cloud.put(&OWN_MAPS.kind.name(&other.cursor.device), incoming, None)).unwrap();
    use crate::bindings::{Choice, Global, Store, Target};
    let mut keys = Store::load(&pc.paths);
    keys.choose(&Target::Global(Global::Minimap), Choice::Unbound);
    pc.keys = Some(keys);
    assert_eq!(pc.round(&cloud).unwrap().failed, 1);
    assert!(cloud.objects.lock().iter().any(|(object, _)| KEYS.kind.is_name(&object.name)));
    assert_eq!(pc.own.of(&game).len(), 2);
    assert_eq!((stored(), &pc.cursor.own_written), (before, &written));
    assert_eq!(pc.cursor.written, bundle, "pin deletions must wait for their map definition");

    assert!(pc.own.rename(&map, "Cellar"));
    pc.round(&cloud).unwrap();
    assert_ne!(pc.cursor.own_written, written);
}
