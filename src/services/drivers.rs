//! Every meter driver and network scanner the app knows, keyed by driver name and vendor. Built
//! once in `src/app.rs`; tests swap it for one holding the fakes.

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::services::network_scanner::NetworkScanner;
use crate::services::plug_driver::PlugDriver;

#[derive(Clone, Default)]
pub struct Drivers {
    drivers: BTreeMap<&'static str, Arc<dyn PlugDriver>>,
    scanners: BTreeMap<&'static str, Arc<dyn NetworkScanner>>,
}

impl Drivers {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_driver(mut self, driver: Arc<dyn PlugDriver>) -> Self {
        self.drivers.insert(driver.name(), driver);
        self
    }

    pub fn with_scanner(mut self, scanner: Arc<dyn NetworkScanner>) -> Self {
        self.scanners.insert(scanner.vendor(), scanner);
        self
    }

    pub fn all(&self) -> impl Iterator<Item = &Arc<dyn PlugDriver>> {
        self.drivers.values()
    }

    pub fn driver(&self, name: &str) -> Option<Arc<dyn PlugDriver>> {
        self.drivers.get(name).cloned()
    }

    pub fn scanner(&self, vendor: &str) -> Option<Arc<dyn NetworkScanner>> {
        self.scanners.get(vendor).cloned()
    }

    /// The driver for a model a scan found, if any driver handles it.
    pub fn driver_for_model(&self, vendor: &str, model: &str) -> Option<Arc<dyn PlugDriver>> {
        self.drivers
            .values()
            .find(|d| {
                d.vendor() == vendor && d.models().iter().any(|m| m.eq_ignore_ascii_case(model))
            })
            .cloned()
    }
}
