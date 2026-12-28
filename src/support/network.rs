//! One network of up to 254 addresses, the part of a private range where a shop's meters can be
//! (022 FR-030). Written as `172.27.50.x`.

use std::fmt;
use std::net::Ipv4Addr;
use std::str::FromStr;

use serde::{Serialize, Serializer};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Network([u8; 3]);

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("not a private network: {0:?}")]
pub struct NetworkError(pub String);

impl Network {
    pub const fn new(a: u8, b: u8, c: u8) -> Self {
        Self([a, b, c])
    }

    /// The network that `ip` is in; none for an address that is not private.
    pub fn of(ip: Ipv4Addr) -> Option<Self> {
        let [a, b, c, _] = ip.octets();
        ip.is_private().then_some(Self([a, b, c]))
    }

    /// Where the router of a network usually is.
    pub fn router(self) -> Ipv4Addr {
        self.at(1)
    }

    pub fn addresses(self) -> impl Iterator<Item = Ipv4Addr> {
        (1..=254).map(move |last| self.at(last))
    }

    /// The networks whose first two numbers are the same, this one included.
    pub fn alike(self) -> impl Iterator<Item = Self> {
        let [a, b, _] = self.0;
        (0..=255).map(move |c| Self([a, b, c]))
    }

    fn at(self, last: u8) -> Ipv4Addr {
        let [a, b, c] = self.0;
        Ipv4Addr::new(a, b, c, last)
    }
}

impl FromStr for Network {
    type Err = NetworkError;

    /// Accepts `10.20.5`, `10.20.5.x`, `10.20.5.0/24` and any address in it.
    fn from_str(typed: &str) -> Result<Self, Self::Err> {
        let err = || NetworkError(typed.to_owned());
        let text = typed.trim();
        let text = text.strip_suffix("/24").unwrap_or(text);
        let parts: Vec<&str> = text.split('.').collect();
        let (first, last) = match parts.as_slice() {
            [a, b, c] => ([a, b, c], "0"),
            [a, b, c, last] => ([a, b, c], *last),
            _ => return Err(err()),
        };
        let number = |part: &str| part.parse::<u8>().map_err(|_| err());
        if !["x", "X", "*"].contains(&last) {
            number(last)?;
        }
        let [a, b, c] = first;
        let ip = Ipv4Addr::new(number(a)?, number(b)?, number(c)?, 1);
        Self::of(ip).ok_or_else(err)
    }
}

impl fmt::Display for Network {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [a, b, c] = self.0;
        write!(f, "{a}.{b}.{c}.x")
    }
}

impl Serialize for Network {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_network_is_read_from_every_way_to_write_it() {
        for typed in [
            "10.20.5",
            " 10.20.5.x ",
            "10.20.5.*",
            "10.20.5.0/24",
            "10.20.5.77",
        ] {
            assert_eq!(typed.parse(), Ok(Network::new(10, 20, 5)), "{typed}");
        }
        assert_eq!(Network::new(10, 20, 5).to_string(), "10.20.5.x");
    }

    #[test]
    fn what_is_no_private_network_is_refused() {
        for typed in [
            "",
            "10.20",
            "8.8.8",
            "172.32.0",
            "10.20.0.0/16",
            "10.20.5.y",
            "10.20.500",
            "10.20.5.1.2",
        ] {
            assert!(typed.parse::<Network>().is_err(), "{typed}");
        }
    }
}
