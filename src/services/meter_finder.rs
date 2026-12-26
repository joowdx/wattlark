//! Contract for finding one maker's meters on the network (022 contracts/meter-driver.md). Apart
//! from reading: a finder needs no sign-in and never sends one.

use std::time::Duration;

use async_trait::async_trait;

use crate::services::meter_driver::{MeterModel, SignIn};
use crate::support::Mac;

const NAME_CHARS: usize = 64;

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
