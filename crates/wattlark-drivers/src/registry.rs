//! Factory of drivers keyed by `devices.driver` (e.g. `tapo.p110m`).

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::{Discoverer, DriverConfig, PlugDriver};

pub type DriverFactory = Arc<dyn Fn(DriverConfig) -> Box<dyn PlugDriver> + Send + Sync>;

#[derive(Clone)]
pub struct DriverSpec {
    /// Stored in `devices.driver`.
    pub id: &'static str,
    /// Vendor of the account it needs (`vendor_accounts.vendor`).
    pub vendor: &'static str,
    /// Device models (as reported by discovery) this driver handles.
    pub models: &'static [&'static str],
    pub factory: DriverFactory,
}

#[derive(Clone, Default)]
pub struct DriverRegistry {
    drivers: BTreeMap<&'static str, DriverSpec>,
    discoverers: BTreeMap<&'static str, Arc<dyn Discoverer>>,
}

impl DriverRegistry {
    /// The registry with every built-in driver (Tapo when the `tapo` feature is on).
    pub fn with_defaults() -> Self {
        #[allow(unused_mut)]
        let mut r = Self::new();
        #[cfg(feature = "tapo")]
        crate::tapo::register(&mut r);
        r
    }

    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, spec: DriverSpec) {
        self.drivers.insert(spec.id, spec);
    }

    pub fn register_discoverer(&mut self, vendor: &'static str, d: Arc<dyn Discoverer>) {
        self.discoverers.insert(vendor, d);
    }

    /// Every registered driver, by id.
    pub fn drivers(&self) -> impl Iterator<Item = &DriverSpec> {
        self.drivers.values()
    }

    pub fn is_supported(&self, driver: &str) -> bool {
        self.drivers.contains_key(driver)
    }

    pub fn spec(&self, driver: &str) -> Option<&DriverSpec> {
        self.drivers.get(driver)
    }

    pub fn create(&self, driver: &str, config: DriverConfig) -> Option<Box<dyn PlugDriver>> {
        self.drivers.get(driver).map(|s| (s.factory)(config))
    }

    /// Discoverer for the vendor of `driver`.
    pub fn discoverer(&self, driver: &str) -> Option<Arc<dyn Discoverer>> {
        let vendor = self.drivers.get(driver)?.vendor;
        self.vendor_discoverer(vendor)
    }

    pub fn vendor_discoverer(&self, vendor: &str) -> Option<Arc<dyn Discoverer>> {
        self.discoverers.get(vendor).cloned()
    }

    /// Driver id for a discovered model, or None when no driver supports it.
    pub fn driver_for_model(&self, vendor: &str, model: &str) -> Option<&'static str> {
        self.drivers
            .values()
            .find(|s| s.vendor == vendor && s.models.iter().any(|m| m.eq_ignore_ascii_case(model)))
            .map(|s| s.id)
    }
}
