//! Contract for finding one maker's meters on the network (022 contracts/meter-driver.md). Apart
//! from reading: a finder needs no sign-in and never sends one.

use std::time::Duration;

use async_trait::async_trait;
use futures::StreamExt;

use crate::services::meter_driver::{MeterModel, SignIn};
use crate::support::{Mac, Network};

const NAME_CHARS: usize = 64;
/// Each address asked needs an open file, and macOS gives a program 256.
const AT_ONCE: usize = 100;

/// What is known of a found meter before a sign-in.
#[derive(Debug, Clone, PartialEq)]
pub enum What {
    Supported(&'static MeterModel),
    /// Its name with the maker's, as "Shelly SHSW-1".
    Unsupported(String),
    /// Only the maker is known, and what the meter asks for.
    Unknown(SignIn),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Found {
    pub mac: Mac,
    pub ip: String,
    /// The meter's own name, if it tells one; see [`own_name`].
    pub name: Option<String>,
    pub asks_password: Option<bool>,
    pub what: What,
}

/// What is at one address, as far as one maker's finder can tell.
#[derive(Debug, Clone, PartialEq)]
pub enum Identified {
    Found(Found),
    Nothing,
    SomethingElse,
}

#[async_trait]
pub trait MeterFinder: Send + Sync {
    /// Name of the driver whose meters it finds.
    fn driver(&self) -> &'static str;
    /// All its meters on the network that answer within `time`.
    async fn scan(&self, time: Duration) -> Vec<Found>;
    /// What is at `ip` (`host` or `host:port`).
    async fn identify(&self, ip: &str, time: Duration) -> Identified;
    /// All its meters on `network`, which no broadcast has to reach: each address is asked by
    /// itself and has `time` to answer.
    async fn sweep(&self, network: Network, time: Duration) -> Vec<Found> {
        let asked = network.addresses().map(|ip| async move {
            match self.identify(&ip.to_string(), time).await {
                Identified::Found(found) => Some(found),
                _ => None,
            }
        });
        let answers = futures::stream::iter(asked).buffer_unordered(AT_ONCE);
        answers.filter_map(std::future::ready).collect().await
    }
}

/// A name as a meter tells it, made fit to store and show: no control characters, no spaces at
/// its ends, at most 64 characters. None when nothing is left.
pub fn own_name(told: &str) -> Option<String> {
    let clean: String = told.chars().filter(|c| !c.is_control()).collect();
    let name: String = clean.trim().chars().take(NAME_CHARS).collect();
    let name = name.trim_end();
    (!name.is_empty()).then(|| name.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn own_names_are_cleaned_and_cut() {
        assert_eq!(own_name(" Wash\u{0}er\n2 "), Some("Washer2".into()));
        assert_eq!(own_name(" \t\r\n"), None);
        assert_eq!(own_name(&"ñ".repeat(80)), Some("ñ".repeat(64)));
    }
}
