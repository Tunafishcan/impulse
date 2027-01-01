//! DELETE of a map's data: marks off and records tombstoned, so a later sync carries the delete; this device's views go.

use std::fs;

use anyhow::{Context, Result, ensure};
use model::Ref;

use crate::{
    map::state::{
        MINE, Saved,
        packs::{self, retire},
        records::{all_off, live},
    },
    storage::{Paths, Stored},
};

/// Whether map `id` has anything of the user's on disk: a view, a mark, a record or a pack. Blocking.
pub fn kept(paths: &Paths, id: &Ref) -> bool {
    let files = paths.map_files(id);
    files.view().is_file() || files.views().is_file() || Saved::read_marks(paths, id).has_records() || !packs::load(&files, id).is_empty()
}

impl Saved {
    /// Map `id`'s marks and records as they are on disk: no map at hand, nothing taken over, no packs.
    pub(in crate::map::state) fn read_marks(paths: &Paths, id: &Ref) -> Self {
        let files = paths.map_files(id);
        Self { progress: Stored::load(files.progress()), mine: Stored::load(files.preset(MINE)), ..Self::default() }
    }

    fn has_records(&self) -> bool {
        self.progress.marks().iter().any(|flags| flags.values().any(|flag| flag.on))
            || live(&self.mine.categories).next().is_some()
            || live(&self.mine.groups).next().is_some()
            || live(&self.mine.icons).next().is_some()
            || live(&self.mine.pins).next().is_some()
    }

    /// Retire the marks and records already in memory, including any just merged.
    pub(in crate::map::state) fn erase(&mut self, paths: &Paths, id: &Ref) -> Result<()> {
        ensure!(self.progress.saves() && self.mine.saves(), "the map's state is of another version");
        let files = paths.map_files(id);
        self.packs = packs::load(&files, id);
        while let Some(pack) = self.packs.last().map(|pack| pack.about.id.clone()) {
            self.remove_pack(&files, &pack)?;
        }
        if self.has_records() || self.mine.pack.is_some() {
            self.progress.get_mut().marks_mut().into_iter().for_each(all_off);
            let mine = self.mine.get_mut();
            retire(&mut mine.categories, &[]);
            retire(&mut mine.groups, &[]);
            retire(&mut mine.icons, &[]);
            retire(&mut mine.pins, &[]);
            mine.pack = None;
        }
        // The views go only once what merges is written.
        self.commit()?;
        for file in [files.view(), files.views()] {
            disk::found(fs::remove_file(&file)).with_context(|| format!("remove {}", file.display()))?;
        }
        Ok(())
    }
}
