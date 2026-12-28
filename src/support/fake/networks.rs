//! Pretend networks around the server: those it is on, and the routers that answer.

use std::net::Ipv4Addr;

use async_trait::async_trait;

use crate::services::network_probe::NetworkProbe;
use crate::support::Network;

#[derive(Default)]
pub struct FakeNetworks {
    own: Vec<Network>,
    routers: Vec<Network>,
    /// Its router answers for every address.
    answers_all: bool,
}

impl FakeNetworks {
    /// A server on `own`, which reaches the networks of `routers` too.
    pub fn new(own: &[&str], routers: &[&str]) -> Self {
        let read = |all: &[&str]| all.iter().map(|n| n.parse().expect("a network")).collect();
        Self {
            own: read(own),
            routers: read(routers),
            answers_all: false,
        }
    }

    pub fn answering_for_all(mut self) -> Self {
        self.answers_all = true;
        self
    }
}

#[async_trait]
impl NetworkProbe for FakeNetworks {
    fn own(&self) -> Vec<Network> {
        self.own.clone()
    }

    async fn answering(&self, addresses: &[Ipv4Addr]) -> Vec<Ipv4Addr> {
        let answers =
            |ip: &&Ipv4Addr| self.answers_all || self.routers.iter().any(|n| n.router() == **ip);
        addresses.iter().filter(answers).copied().collect()
    }
}
