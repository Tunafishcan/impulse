//! What each PC has one small object of in the store, `<kind>-<device>.json`, which only it writes: its hotkeys, the user's
//! own maps. A round reads the others' that changed, merges them, and writes this PC's when it differs from the last written.

use model::{Cloud, Failure, Object};
use sha2::{Digest, Sha256};

use super::{
    Report,
    cursor::Cursor,
    own::{Changed, Kind},
};
use crate::{
    bindings,
    map::{
        own,
        state::{self, Unread},
    },
    storage::{Stored, hex},
};

const MOST: u64 = 4 << 20;

pub(super) struct Small {
    pub kind: Kind,
    open: fn(Vec<u8>) -> Result<Vec<u8>, Unread>,
    /// The digest of the one this PC last wrote.
    written: fn(&mut Cursor) -> &mut String,
}

pub(super) const KEYS: Small = Small {
    kind: Kind { prefix: "keys-", suffix: ".json", most: MOST, what: "hotkeys of the store" },
    open: |document| {
        state::readable(&document, bindings::WIRE)?;
        bindings::readable(&document).map_err(|e| Unread::Damaged(format!("not a document: {e}")))?;
        Ok(document)
    },
    written: |cursor| &mut cursor.keys_written,
};

pub(super) const OWN_MAPS: Small = Small {
    kind: Kind { prefix: "own-", suffix: ".json", most: MOST, what: "own maps of the store" },
    open: |document| {
        state::readable(&document, own::WIRE)?;
        own::readable(&document).map_err(|e| Unread::Damaged(format!("not a document: {e:#}")))?;
        Ok(document)
    },
    written: |cursor| &mut cursor.own_written,
};

impl Small {
    /// None defers dependent records too. An empty answer needs no upload.
    pub async fn merge(
        &self,
        cloud: &dyn Cloud,
        objects: &[Object],
        cursor: &mut Stored<Cursor>,
        merge: &mut impl AsyncFnMut(Vec<Vec<u8>>) -> anyhow::Result<Vec<u8>>,
        report: &mut Report,
    ) -> Result<Option<Vec<u8>>, Failure> {
        let Changed { opened, own_newer } = self.kind.changed(cloud, objects, cursor, report, self.open).await?;
        let (read, documents): (Vec<_>, Vec<_>) = opened.into_iter().unzip();
        let ours = match merge(documents).await {
            Ok(ours) => ours,
            Err(e) => {
                log::warn!("{} not merged: {e:#}", self.kind.what);
                report.failed += 1;
                return Ok(None);
            }
        };
        read.into_iter().for_each(|object| cursor.get_mut().took(object));
        if own_newer {
            return Ok(None);
        }
        if ours.len() as u64 > self.kind.most {
            log::warn!("{} exceeds {} bytes: not written", self.kind.what, self.kind.most);
            report.failed += 1;
            return Ok(None);
        }
        Ok(Some(ours))
    }

    pub async fn write(&self, cloud: &dyn Cloud, objects: &[Object], cursor: &mut Stored<Cursor>, ours: Vec<u8>) -> Result<(), Failure> {
        if ours.is_empty() {
            return Ok(());
        }
        let own = self.kind.own(objects, cursor);
        let digest = hex(&Sha256::digest(&ours));
        if own.is_empty() || *(self.written)(cursor.get_mut()) != digest {
            self.kind.write(cloud, &own, cursor, ours).await?;
            *(self.written)(cursor.get_mut()) = digest;
        }
        self.kind.remove_repeats(cloud, &own).await;
        Ok(())
    }
}
