//! Every meter driver and finder the app knows, keyed by driver name. Built once in `src/app.rs`;
//! tests swap it for one holding the fakes. The plug drivers and network scanners beside them go
//! with T036 of 022.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use futures::StreamExt;
use futures::future::join_all;
use futures::stream::FuturesUnordered;

use crate::services::meter_driver::{MeterDriver, MeterModel};
use crate::services::meter_finder::{Found, Identified, MeterFinder};
use crate::services::network_scanner::NetworkScanner;
use crate::services::plug_driver::PlugDriver;

#[derive(Clone, Default)]
pub struct Drivers {
    drivers: BTreeMap<&'static str, Arc<dyn PlugDriver>>,
    scanners: BTreeMap<&'static str, Arc<dyn NetworkScanner>>,
    meters: BTreeMap<&'static str, Arc<dyn MeterDriver>>,
    finders: BTreeMap<&'static str, Arc<dyn MeterFinder>>,
}

/// A meter one of the finders found, with the driver that reads it.
#[derive(Clone)]
pub struct FoundMeter {
    pub driver: Arc<dyn MeterDriver>,
    pub found: Found,
}

/// What is at one address, as far as all makers together can tell.
pub enum AtAddress {
    Meter(FoundMeter),
    SomethingElse,
    Nothing,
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

    pub fn with_meters(mut self, driver: Arc<dyn MeterDriver>) -> Self {
        self.meters.insert(driver.name(), driver);
        self
    }

    pub fn with_finder(mut self, finder: Arc<dyn MeterFinder>) -> Self {
        self.finders.insert(finder.driver(), finder);
        self
    }

    /// The driver called `name`: its maker, its app, whose accounts it uses and how it locks.
    pub fn meters(&self, name: &str) -> Option<Arc<dyn MeterDriver>> {
        self.meters.get(name).cloned()
    }

    pub fn finder(&self, driver: &str) -> Option<Arc<dyn MeterFinder>> {
        self.finders.get(driver).cloned()
    }

    pub fn finders(&self) -> impl Iterator<Item = &Arc<dyn MeterFinder>> {
        self.finders.values()
    }

    /// The model that calls itself `code`: its name, kind, sign-in, switch and channels.
    pub fn model(&self, driver: &str, code: &str) -> Option<&'static MeterModel> {
        self.meters.get(driver)?.model(code)
    }

    /// The driver whose accounts belong to `vendor`.
    pub fn of_vendor(&self, vendor: &str) -> Option<Arc<dyn MeterDriver>> {
        self.meters
            .values()
            .find(|d| d.vendor() == Some(vendor))
            .cloned()
    }

    /// The makers whose meters sign in with an account.
    pub fn vendors(&self) -> impl Iterator<Item = &'static str> {
        self.meters.values().filter_map(|d| d.vendor())
    }

    /// Every supported model with its driver, maker by maker.
    pub fn supported(&self) -> impl Iterator<Item = (&Arc<dyn MeterDriver>, &'static MeterModel)> {
        self.meters
            .values()
            .flat_map(|d| d.models().iter().map(move |m| (d, m)))
    }

    /// What the owner calls a meter of this model, as "Tapo P110M"; the code when the model is no
    /// longer known.
    pub fn called(&self, driver: &str, code: &str) -> String {
        let name = self.model(driver, code).map_or(code, |model| model.name);
        match self.meters.get(driver) {
            Some(driver) => format!("{} {name}", driver.maker()),
            None => name.to_owned(),
        }
    }

    /// Every meter on the network that answers within `time`, whoever made it, once each.
    pub async fn find_all(&self, time: Duration) -> Vec<FoundMeter> {
        let asked = self.finders().map(|finder| async move {
            let found = finder.scan(time).await;
            (finder.driver(), found)
        });
        let mut all: Vec<FoundMeter> = Vec::new();
        for (driver, found) in join_all(asked).await {
            let Some(driver) = self.meters(driver) else {
                continue;
            };
            for found in found {
                if !all.iter().any(|one| one.found.mac == found.mac) {
                    let driver = driver.clone();
                    all.push(FoundMeter { driver, found });
                }
            }
        }
        all
    }

    /// What is at `ip`: all makers are asked at once, and the first that knows its meter wins.
    pub async fn identify(&self, ip: &str, time: Duration) -> AtAddress {
        let mut answers: FuturesUnordered<_> = self
            .finders()
            .map(|finder| async move { (finder.driver(), finder.identify(ip, time).await) })
            .collect();
        let mut at = AtAddress::Nothing;
        while let Some((driver, answer)) = answers.next().await {
            match (answer, self.meters(driver)) {
                (Identified::Found(found), Some(driver)) => {
                    return AtAddress::Meter(FoundMeter { driver, found });
                }
                (Identified::Nothing, _) => {}
                _ => at = AtAddress::SomethingElse,
            }
        }
        at
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::services::meter_driver::{MeterAddress, MeterConnection, MeterKind, SignIn};

    struct Maker {
        name: &'static str,
        vendor: Option<&'static str>,
        models: &'static [MeterModel],
    }

    impl MeterDriver for Maker {
        fn name(&self) -> &'static str {
            self.name
        }
        fn maker(&self) -> &'static str {
            self.name
        }
        fn app(&self) -> &'static str {
            "the app"
        }
        fn vendor(&self) -> Option<&'static str> {
            self.vendor
        }
        fn models(&self) -> &'static [MeterModel] {
            self.models
        }
        fn retry_after_refusal(&self) -> Duration {
            Duration::from_secs(60)
        }
        fn locked_for(&self) -> Option<Duration> {
            None
        }
        fn connect(&self, _: MeterAddress) -> Box<dyn MeterConnection> {
            unreachable!("nothing is read here")
        }
    }

    const fn model(name: &'static str, codes: &'static [&'static str]) -> MeterModel {
        MeterModel {
            name,
            codes,
            kind: MeterKind::Plug,
            sign_in: SignIn::Nothing,
            switch: false,
            channels: 1,
            tried: false,
        }
    }

    static ONE: [MeterModel; 2] = [model("Small", &["S-1", "S-1b"]), model("Big", &["B-1"])];
    static OTHER: [MeterModel; 1] = [model("Third", &["S-1"])];

    fn registry() -> Drivers {
        Drivers::new()
            .with_meters(Arc::new(Maker {
                name: "one",
                vendor: Some("one-cloud"),
                models: &ONE,
            }))
            .with_meters(Arc::new(Maker {
                name: "other",
                vendor: None,
                models: &OTHER,
            }))
    }

    #[test]
    fn a_code_is_looked_up_with_its_own_maker() {
        let drivers = registry();
        assert_eq!(drivers.model("one", "s-1B").unwrap().name, "Small");
        assert_eq!(drivers.model("other", "S-1").unwrap().name, "Third");
        assert!(drivers.model("other", "B-1").is_none());
        assert!(drivers.model("nobody", "S-1").is_none());
    }

    #[test]
    fn an_account_belongs_to_one_maker() {
        let drivers = registry();
        assert_eq!(drivers.of_vendor("one-cloud").unwrap().name(), "one");
        assert!(drivers.of_vendor("other").is_none());
    }

    #[test]
    fn the_supported_list_has_every_model_with_its_maker() {
        let drivers = registry();
        let all: Vec<_> = drivers
            .supported()
            .map(|(d, m)| (d.maker(), m.name))
            .collect();
        assert_eq!(all, [("one", "Small"), ("one", "Big"), ("other", "Third")]);
    }
}
