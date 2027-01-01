use std::path::PathBuf;

use futures::{
    FutureExt, StreamExt,
    future::{self, BoxFuture},
    stream::{self, BoxStream},
};
use model::{Failure, Folder, Part, Ref, SourceId, Step, Store};

use super::{Registry, unserved};

impl Registry {
    pub fn folders(&self) -> BoxFuture<'static, Vec<Folder>> {
        self.gather(|c| c.folders.as_ref(), |source| source.folders())
    }

    pub fn set_folder(&self, id: &Ref, path: PathBuf) -> Option<BoxFuture<'static, Folder>> {
        let (source, _) = self.route(id.source(), |c| c.folders.as_ref())?;
        Some(source.set_folder(id, path))
    }

    pub fn stores(&self) -> BoxFuture<'static, Vec<Store>> {
        self.gather(|c| c.caches.as_ref(), |source| source.stores())
    }

    pub fn clear(&self, id: &Ref) -> BoxFuture<'static, ()> {
        self.route(id.source(), |c| c.caches.as_ref()).map_or_else(|| future::ready(()).boxed(), |(source, _)| source.clear(id))
    }

    pub fn parts(&self) -> BoxFuture<'static, Vec<Part>> {
        self.gather(|c| c.setup.as_ref(), |source| source.parts())
    }

    pub fn check(&self, source: &SourceId) -> BoxFuture<'static, Result<(), Failure>> {
        self.route(source, |c| c.setup.as_ref())
            .map_or_else(|| future::ready(Err(unserved(source.as_str()))).boxed(), |(source, _)| source.check())
    }

    pub fn get(&self, part: &Ref, version: Option<&str>) -> BoxStream<'static, Step> {
        self.route(part.source(), |c| c.setup.as_ref())
            .map_or_else(|| stream::iter([Step::Done(Err(unserved(part)))]).boxed(), |(source, scope)| scope.cut(source.get(part, version)))
    }

    pub fn remove_version(&self, part: &Ref, version: &str) -> BoxFuture<'static, Result<(), Failure>> {
        self.route(part.source(), |c| c.setup.as_ref())
            .map_or_else(|| future::ready(Err(unserved(part))).boxed(), |(source, _)| source.remove(part, version))
    }
}
