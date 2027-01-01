//! Keeping the user's maps, those they made too, and hotkeys the same on their PCs, through a store of named objects
//! (`model::Cloud`).
//!
//! Each PC writes one object holding all it knows of every map (the others' merged in), and only it writes it (`own`,
//! `bundle`); it reads the others' and merges them in. So what one has that the store lacks comes back with its next
//! round. No GPUI: where a map's state lives while it is held is the caller's, who merges
//! through the closure it gives `cycle`.

mod bundle;
mod cursor;
mod files;
mod own;
mod small;
#[cfg(test)]
mod tests;

use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    time::Instant,
};

use blocking::unblock;
use model::{Cloud, Failure, FailureKind, Object, Ref};

pub use self::cursor::Cursor;
use self::{
    bundle::Opened,
    own::Changed,
    small::{KEYS, OWN_MAPS},
};
use crate::{
    map::state::{self, Merged},
    storage::{Paths, Stored},
};

/// What a skipped object was read by: a newer build may read what this one cannot.
const BUILD: &str = env!("CARGO_PKG_VERSION");

/// What a round did.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report {
    /// Maps that took in another PC's.
    pub merged: usize,
    /// This PC's maps written.
    pub pushed: usize,
    /// Bundles of a newer format than this build reads: left as they are.
    pub newer: usize,
    /// Bundles, maps in them and files not taken for what they are.
    pub damaged: usize,
    /// Maps whose merge failed here, and files not brought or sent but by a lost connection; the round went on.
    pub failed: usize,
    /// Files brought from the store and sent to it.
    pub fetched: usize,
    pub sent: usize,
    /// The store had no room for a file: the files wait, the maps went.
    pub full: bool,
    /// What the store holds, as this round leaves it.
    pub stored: Held,
}

/// Bytes the store holds, by kind.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Held {
    /// The PCs' bundles of maps.
    pub maps: u64,
    /// The pictures, clips and icons they name.
    pub files: u64,
}

/// Where a round is, once it read the store.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// Merging the maps: the one it is at, of all.
    Maps { done: usize, of: usize },
    /// Moving the files: those done with (moved or left), of all.
    Files { done: usize, of: usize },
    /// Writing this PC's maps.
    Writing,
}

/// The store's objects, by what they are.
#[derive(Default)]
struct Listed {
    bundles: Vec<Object>,
    keys: Vec<Object>,
    own_maps: Vec<Object>,
    /// By the name of the file each is.
    files: HashMap<String, Vec<Object>>,
}

/// What a round has to merge.
struct Pulled {
    /// By the map's `Ref` text: the map and its documents new since the last round.
    maps: BTreeMap<String, (Ref, Vec<Vec<u8>>)>,
    /// The bundles read, each with its maps (as `Ref` text): taken in once all of them merged.
    bundles: Vec<(Object, Vec<String>)>,
    /// This PC's own bundle is of a newer format: it is not written over.
    own_newer: bool,
}

/// What this PC holds of the maps once they merged.
#[derive(Default)]
struct Ours {
    documents: Vec<Vec<u8>>,
    /// The files the maps name.
    named: BTreeSet<String>,
    /// The maps (as `Ref` text) whose merge failed.
    failed: BTreeSet<String>,
}

/// What this PC gives a round of its own.
pub struct Local {
    pub paths: Paths,
    /// Whether pictures and clips go too.
    pub media: bool,
}

/// Merge definitions before map data so each `merge` can retire deleted maps, even without incoming pins.
/// The caller saves the cursor after the round.
pub async fn cycle(
    cloud: &dyn Cloud,
    cursor: &mut Stored<Cursor>,
    Local { paths, media }: Local,
    mut own: impl AsyncFnMut(Vec<Vec<u8>>) -> anyhow::Result<Vec<u8>>,
    keys: Option<impl AsyncFnMut(Vec<Vec<u8>>) -> anyhow::Result<Vec<u8>>>,
    mut step: impl FnMut(Step),
    mut merge: impl AsyncFnMut(Ref, Vec<Vec<u8>>) -> anyhow::Result<Merged>,
) -> Result<Report, Failure> {
    let mut laps = vec![Instant::now()];
    let mut report = Report::default();
    let listed = list(cloud, &mut report.stored).await?;
    laps.push(Instant::now());
    let mut pulled = pull(cloud, &listed.bundles, cursor, &mut report).await?;
    // A map's deletion governs even pins that arrive in a later bundle.
    if let Some(definitions) = OWN_MAPS.merge(cloud, &listed.own_maps, cursor, &mut own, &mut report).await? {
        // Include the last edits made while the boards were waiting for the definitions.
        let media = media.then(|| paths.map_media());
        let local = unblock(move || state::known(&paths)).await.map_err(|e| {
            log::warn!("the maps' folders not read: {e}");
            Failure::new(FailureKind::Internal)
        })?;
        for state::Known { id, .. } in local {
            pulled.maps.entry(id.to_string()).or_insert_with(|| (id, Vec::new()));
        }
        laps.push(Instant::now());
        let ours = merge_each(pulled.maps, &mut merge, &mut step, &mut report).await;
        let unchanged = pulled.bundles.is_empty();
        for (bundle, maps) in pulled.bundles {
            if !maps.iter().any(|map| ours.failed.contains(map)) {
                cursor.get_mut().took(bundle);
            }
        }
        laps.push(Instant::now());

        // A pin deletion must not reach peers before the map deletion that caused it.
        let written = OWN_MAPS.write(cloud, &listed.own_maps, cursor, definitions).await;
        if let Err(error) = &written {
            if error.kind != FailureKind::Full {
                return Err(error.clone());
            }
            report.full = true;
        }
        let whole = ours.failed.is_empty() && report.newer == 0 && report.damaged == 0;
        let mut unnamed: Vec<Object> =
            listed.files.iter().filter(|(name, _)| !ours.named.contains(*name)).flat_map(|(_, copies)| copies.clone()).collect();
        // Before the maps that name them: another PC finds them as it reads those.
        if let Some(dir) = media {
            files::carry(cloud, cursor, dir, listed.files, ours.named, &mut report, |done, of| step(Step::Files { done, of })).await?;
        }
        laps.push(Instant::now());
        if written.is_err() {
            // Only previously confirmed orphans are safe while the old bundle still stands.
            unnamed.retain(|file| unchanged && cursor.unnamed.contains_key(&file.handle));
        } else if !pulled.own_newer && ours.failed.is_empty() && !ours.documents.is_empty() {
            push(cloud, &listed.bundles, cursor, ours.documents, &mut step, &mut report).await?;
        }
        // After the push: this PC's last bundle may name a file until it is written over.
        files::sweep(cloud, cursor, unnamed, whole && report.failed == 0, &mut report).await?;
        written?;
    }
    if let Some(mut merge) = keys
        && let Some(keys) = KEYS.merge(cloud, &listed.keys, cursor, &mut merge, &mut report).await?
    {
        KEYS.write(cloud, &listed.keys, cursor, keys).await?;
    }
    laps.push(Instant::now());
    let took: Vec<u128> = laps.windows(2).map(|lap| (lap[1] - lap[0]).as_millis()).collect();
    log::debug!("sync round: list, read, merge, files, write and keys took {took:?} ms");
    Ok(report)
}

/// Empties the store. What another PC writes meanwhile is looked for again, a few times.
pub async fn wipe(cloud: &dyn Cloud) -> Result<(), Failure> {
    for _ in 0..3 {
        let objects = cloud.list().await?;
        if objects.is_empty() {
            break;
        }
        files::drop_all(cloud, &objects).await?;
    }
    Ok(())
}

async fn list(cloud: &dyn Cloud, stored: &mut Held) -> Result<Listed, Failure> {
    let mut listed = Listed::default();
    for object in cloud.list().await? {
        if small::KEYS.kind.is_name(&object.name) {
            listed.keys.push(object);
        } else if small::OWN_MAPS.kind.is_name(&object.name) {
            listed.own_maps.push(object);
        } else if bundle::KIND.is_name(&object.name) {
            stored.maps += object.size;
            listed.bundles.push(object);
        } else if let Some(name) = files::parse_name(&object.name) {
            stored.files += object.size;
            listed.files.entry(name.to_owned()).or_default().push(object);
        }
    }
    Ok(listed)
}

/// The bundles new since the last round, grouped by map.
async fn pull(cloud: &dyn Cloud, bundles: &[Object], cursor: &mut Stored<Cursor>, report: &mut Report) -> Result<Pulled, Failure> {
    let Changed { opened, own_newer } = bundle::KIND.changed(cloud, bundles, cursor, report, bundle::open).await?;
    let mut pulled = Pulled { maps: BTreeMap::new(), bundles: Vec::new(), own_newer };
    for (object, Opened { maps, damaged }) in opened {
        report.damaged += damaged;
        let mut held = Vec::with_capacity(maps.len());
        for (id, document) in maps {
            let text = id.to_string();
            pulled.maps.entry(text.clone()).or_insert_with(|| (id, Vec::new())).1.push(document);
            held.push(text);
        }
        // One with a damaged map is read again each round: what that map names is unknown.
        if damaged == 0 {
            pulled.bundles.push((object, held));
        }
    }
    Ok(pulled)
}

/// Each of `maps` through `merge`; one that fails is logged, and the others go on.
async fn merge_each(
    maps: BTreeMap<String, (Ref, Vec<Vec<u8>>)>,
    merge: &mut impl AsyncFnMut(Ref, Vec<Vec<u8>>) -> anyhow::Result<Merged>,
    step: &mut impl FnMut(Step),
    report: &mut Report,
) -> Ours {
    let (of, mut ours) = (maps.len(), Ours::default());
    for (done, (text, (id, documents))) in maps.into_iter().enumerate() {
        step(Step::Maps { done, of });
        let new = !documents.is_empty();
        match merge(id, documents).await {
            Ok(merged) => {
                report.merged += usize::from(new);
                ours.named.extend(merged.media);
                ours.documents.push(merged.bytes);
            }
            Err(e) => {
                log::warn!("a map's documents not merged: {e:#}");
                report.failed += 1;
                ours.failed.insert(text);
            }
        }
    }
    ours
}

/// Writes this PC's bundle of `documents`, unless the store already has it, and removes its repeats. `bundles`: the
/// store's.
async fn push(
    cloud: &dyn Cloud,
    bundles: &[Object],
    cursor: &mut Stored<Cursor>,
    documents: Vec<Vec<u8>>,
    step: &mut impl FnMut(Step),
    report: &mut Report,
) -> Result<(), Failure> {
    let own = bundle::KIND.own(bundles, cursor);
    let last = (!own.is_empty()).then(|| cursor.written.clone());
    let packed = match unblock(move || bundle::pack(&documents, last.as_deref())).await {
        Ok(packed) => packed,
        // The others would refuse it whole: the last one written stays.
        Err(why) => {
            log::warn!("this PC's maps not written: {why}");
            report.failed += 1;
            return Ok(());
        }
    };
    if let Some((digest, bytes)) = packed {
        step(Step::Writing);
        let size = bundle::KIND.write(cloud, &own, cursor, bytes).await?;
        cursor.get_mut().written = digest;
        report.pushed += 1;
        report.stored.maps = report.stored.maps.saturating_sub(own.first().map_or(0, |object| object.size)) + size;
    }
    let freed = bundle::KIND.remove_repeats(cloud, &own).await;
    report.stored.maps = report.stored.maps.saturating_sub(freed);
    Ok(())
}
