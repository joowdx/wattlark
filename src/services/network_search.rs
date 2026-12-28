//! Looking for meters on every network the server can reach (022 FR-030). A broadcast stays on the
//! server's own network, so on the others each address is asked by itself. Which networks there
//! are is told by their routers, and by the owner for the rest.

use std::collections::BTreeSet;
use std::time::Duration;

use serde::Serialize;

use super::drivers::{Drivers, FoundMeter};
use super::meter_finder::{Found, MeterFinder};
use super::network_probe::NetworkProbe;
use crate::support::Network;

/// How long one address of another network has to answer.
pub const EACH: Duration = Duration::from_secs(1);
/// A router that answers for networks that are not there makes more than this.
const MOST: usize = 32;

/// How far a search is: `done` of `of` networks, and the one that is searched now.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Progress {
    pub network: Option<Network>,
    pub done: usize,
    pub of: usize,
}

impl Drivers {
    /// Every meter that answers a broadcast within `time`, or on one of the networks: those the
    /// server is on, those near them that have a router, and `saved`. Tells how far it is.
    pub async fn search(
        &self,
        saved: &[Network],
        time: Duration,
        tell: impl Fn(Progress) + Send + Sync,
    ) -> Vec<FoundMeter> {
        let far = async {
            let networks = self.networks(saved).await;
            let of = networks.len();
            let mut found = Vec::new();
            for (done, network) in networks.into_iter().enumerate() {
                tell(Progress {
                    network: Some(network),
                    done,
                    of,
                });
                found.extend(self.sweep(network, EACH).await);
            }
            tell(Progress {
                network: None,
                done: of,
                of,
            });
            found
        };
        let (mut all, far) = tokio::join!(self.find_all(time), far);
        for one in far {
            if !all.iter().any(|known| known.found.mac == one.found.mac) {
                all.push(one);
            }
        }
        all
    }

    /// Looks again for the meters of `finder` after one was lost at `last`: by broadcast, and
    /// also address by address on the network of `last` when a broadcast does not reach it.
    pub async fn look_again(
        &self,
        finder: &dyn MeterFinder,
        far: Option<Network>,
        time: Duration,
    ) -> Vec<Found> {
        let Some(network) = far else {
            return finder.scan(time).await;
        };
        let (mut found, more) = tokio::join!(finder.scan(time), finder.sweep(network, EACH));
        found.extend(more);
        found
    }

    /// The network of the address `ip`, when the server is not on it.
    pub fn far_network(&self, ip: &str) -> Option<Network> {
        let network = Network::of(ip.parse().ok()?)?;
        let own = self.probe()?.own();
        (!own.contains(&network)).then_some(network)
    }

    /// The networks to search, the server's own first.
    async fn networks(&self, saved: &[Network]) -> Vec<Network> {
        let mut networks = Vec::new();
        if let Some(probe) = self.probe() {
            networks = probe.own();
            networks.extend(with_router(probe.as_ref(), &networks).await);
        }
        networks.extend(saved);
        let mut seen = BTreeSet::new();
        networks.retain(|network| seen.insert(*network));
        networks
    }
}

/// The networks near `own` whose router answers: those with the same first two numbers, and
/// 192.168.x, which most routers start with.
async fn with_router(probe: &dyn NetworkProbe, own: &[Network]) -> Vec<Network> {
    let home = Network::new(192, 168, 0);
    let near: BTreeSet<Network> = own.iter().chain([&home]).flat_map(|n| n.alike()).collect();
    let routers: Vec<_> = near.iter().map(|network| network.router()).collect();
    let answering = probe.answering(&routers).await;
    if answering.len() > MOST {
        tracing::warn!(
            networks = answering.len(),
            "a router answers for networks that are not there; only the own and saved are searched"
        );
        return Vec::new();
    }
    answering.into_iter().filter_map(Network::of).collect()
}
