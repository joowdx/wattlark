//! Contract for seeing which networks the server can reach (022 FR-030), apart from the meters on
//! them.

use std::net::Ipv4Addr;

use async_trait::async_trait;

use crate::support::Network;

#[async_trait]
pub trait NetworkProbe: Send + Sync {
    /// The private networks that the server itself is on.
    fn own(&self) -> Vec<Network>;
    /// Those of `addresses` where something answers.
    async fn answering(&self, addresses: &[Ipv4Addr]) -> Vec<Ipv4Addr>;
}
