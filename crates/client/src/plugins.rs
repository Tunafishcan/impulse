//! Plugin registrations follow committed store changes. All host calls block.

use std::{path::Path, sync::Arc};

use model::{Approval, Failure, Installed, PluginHost, SourceId, Value};

use crate::Registry;

pub struct Plugins {
    host: Arc<dyn PluginHost>,
    registry: Arc<Registry>,
}

impl Plugins {
    pub fn new(host: Arc<dyn PluginHost>, registry: Arc<Registry>) -> Self {
        Self { host, registry }
    }

    /// Adds every enabled plugin that opens; one that does not keeps its failure.
    pub fn start(&self) {
        for id in self.host.enabled() {
            if let Err(e) = self.activate(&id) {
                log::warn!("plugin {}: {e}", id.as_str());
            }
        }
    }

    pub fn list(&self) -> Vec<Installed> {
        self.host.list()
    }

    pub fn inspect(&self, pick: &Path) -> Result<Approval, Failure> {
        self.host.inspect(pick)
    }

    pub fn install(&self, pick: &Path, approval: &Approval) -> Result<(), Failure> {
        self.host.install(pick, approval)?;
        self.activate(&approval.id)
    }

    pub fn set_enabled(&self, id: &SourceId, on: bool) -> Result<(), Failure> {
        self.host.set_enabled(id, on)?;
        if on {
            self.activate(id)
        } else {
            self.registry.remove(id);
            Ok(())
        }
    }

    pub fn remove(&self, id: &SourceId) -> Result<(), Failure> {
        self.host.remove(id)?;
        self.registry.remove(id);
        Ok(())
    }

    pub fn set_value(&self, id: &SourceId, setting: &str, value: Value) -> Result<(), Failure> {
        if self.host.set_value(id, setting, value)? {
            self.activate(id)?;
        }
        Ok(())
    }

    fn activate(&self, id: &SourceId) -> Result<(), Failure> {
        match self.host.open(id) {
            Ok(capabilities) => {
                self.registry.add(capabilities);
                Ok(())
            }
            Err(error) => {
                // The saved version or settings supersede the old instance even if the new one won't open.
                self.registry.remove(id);
                Err(error)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use model::{Capabilities, FailureKind, Maps, Source};
    use parking_lot::Mutex;

    use super::*;

    struct Source1(SourceId);

    impl Source for Source1 {
        fn id(&self) -> SourceId {
            self.0.clone()
        }
    }

    impl Maps for Source1 {
        fn map(&self, _: &model::MapOffer, _: &model::Locale) -> futures::stream::BoxStream<'static, model::Snapshot<model::Map>> {
            Box::pin(futures::stream::empty())
        }
    }

    /// Plugins by id, enabled or not; `broken` ones do not open.
    #[derive(Default)]
    struct Fake {
        plugins: Mutex<Vec<(SourceId, bool)>>,
        broken: Mutex<Vec<SourceId>>,
        /// The lock cannot be saved.
        stuck: bool,
    }

    impl PluginHost for Fake {
        fn enabled(&self) -> Vec<SourceId> {
            self.plugins.lock().iter().filter(|(_, enabled)| *enabled).map(|(id, _)| id.clone()).collect()
        }
        fn list(&self) -> Vec<Installed> {
            panic!("registration must not measure caches or load settings")
        }
        fn inspect(&self, _: &Path) -> Result<Approval, Failure> {
            Err(Failure::new(FailureKind::Unsupported))
        }
        fn install(&self, _: &Path, approval: &Approval) -> Result<(), Failure> {
            self.plugins.lock().push((approval.id.clone(), true));
            Ok(())
        }
        fn open(&self, id: &SourceId) -> Result<Capabilities, Failure> {
            if self.broken.lock().contains(id) {
                return Err(Failure::new(FailureKind::Refused));
            }
            Ok(Capabilities { maps: Some(Arc::new(Source1(id.clone()))), ..Capabilities::default() })
        }
        fn set_enabled(&self, id: &SourceId, on: bool) -> Result<(), Failure> {
            self.save()?;
            self.plugins.lock().iter_mut().filter(|(known, _)| known == id).for_each(|(_, enabled)| *enabled = on);
            Ok(())
        }
        fn remove(&self, id: &SourceId) -> Result<(), Failure> {
            self.save()?;
            self.plugins.lock().retain(|(known, _)| known != id);
            Ok(())
        }
        fn set_value(&self, id: &SourceId, _: &str, _: Value) -> Result<bool, Failure> {
            self.save()?;
            Ok(self.enabled().contains(id))
        }
    }

    impl Fake {
        fn save(&self) -> Result<(), Failure> {
            if self.stuck { Err(Failure::new(FailureKind::Internal)) } else { Ok(()) }
        }
    }

    fn id(name: &str) -> SourceId {
        SourceId::new(name).unwrap()
    }

    #[test]
    fn start_adds_the_enabled_plugins_that_open_and_disabling_or_removing_takes_them_out() {
        let fake = Fake {
            plugins: Mutex::new(vec![(id("plugin-a"), true), (id("plugin-b"), false), (id("plugin-c"), true)]),
            broken: Mutex::new(vec![id("plugin-c")]),
            ..Fake::default()
        };
        let registry = Arc::new(Registry::default());
        let fake = Arc::new(fake);
        let plugins = Plugins::new(fake.clone(), registry.clone());
        plugins.start();
        let there = || ["plugin-a", "plugin-b", "plugin-c"].map(|name| registry.has(&id(name)));
        assert_eq!(there(), [true, false, false]);
        plugins.set_enabled(&id("plugin-b"), true).unwrap();
        assert_eq!(there(), [true, true, false]);
        assert!(plugins.set_enabled(&id("plugin-c"), true).is_err(), "a broken plugin stays out");
        plugins.set_enabled(&id("plugin-a"), false).unwrap();
        plugins.remove(&id("plugin-b")).unwrap();
        assert_eq!(there(), [false, false, false]);
        assert!(fake.plugins.lock().iter().all(|(known, _)| *known != id("plugin-b")));
    }

    #[test]
    fn a_refused_save_never_interrupts_the_registration() {
        let plugin = id("plugin-a");
        let fake = Fake { plugins: Mutex::new(vec![(plugin.clone(), true)]), stuck: true, ..Fake::default() };
        let registry = Arc::new(Registry::default());
        let plugins = Plugins::new(Arc::new(fake), registry.clone());
        plugins.start();
        let mut changes = registry.changes();
        assert!(plugins.set_enabled(&plugin, false).is_err());
        assert!(plugins.set_value(&plugin, "level", Value::Number(2.)).is_err());
        assert!(plugins.remove(&plugin).is_err());
        assert!(registry.has(&plugin));
        assert!(matches!(changes.try_recv(), Err(futures::channel::mpsc::TryRecvError::Empty)));
    }

    #[test]
    fn a_failed_reopen_retires_the_old_instance_and_the_next_edit_retries() {
        let plugin = id("plugin-a");
        let host = Arc::new(Fake { plugins: Mutex::new(vec![(plugin.clone(), true)]), ..Fake::default() });
        let registry = Arc::new(Registry::default());
        let plugins = Plugins::new(host.clone(), registry.clone());
        plugins.start();
        host.broken.lock().push(plugin.clone());
        assert!(plugins.set_value(&plugin, "level", Value::Number(2.)).is_err());
        assert!(!registry.has(&plugin));
        host.broken.lock().clear();
        plugins.set_value(&plugin, "level", Value::Number(3.)).unwrap();
        assert!(registry.has(&plugin));
    }

    #[test]
    fn a_value_replaces_a_running_plugin_and_leaves_a_stopped_one_out() {
        let fake = Fake { plugins: Mutex::new(vec![(id("plugin-a"), true), (id("plugin-b"), false)]), ..Fake::default() };
        let registry = Arc::new(Registry::default());
        let plugins = Plugins::new(Arc::new(fake), registry.clone());
        plugins.start();
        let mut changes = registry.changes();
        plugins.set_value(&id("plugin-a"), "level", Value::Number(2.)).unwrap();
        plugins.set_value(&id("plugin-b"), "level", Value::Number(2.)).unwrap();
        let told = [(); 2].map(|_| changes.try_recv().unwrap());
        assert_eq!(told.map(|c| (c.source, c.added)), [(id("plugin-a"), false), (id("plugin-a"), true)]);
        assert!(!registry.has(&id("plugin-b")));
    }
}
