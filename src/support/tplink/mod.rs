//! TP-Link Tapo meters on the LAN: the KLAP and TPAP transports, the driver over them and the
//! discovery datagrams, as the tapo crate 0.13.0 speaks them.

pub mod credential;
pub mod crypto;
pub mod discovery;
mod driver;
mod errors;
mod finder;
mod http;
pub mod klap;
pub mod spake2p;
mod tls;
pub mod tpap;
mod tpap_cipher;
mod tpap_login;

pub use driver::{DRIVER, NewTransport, TplinkDriver, VENDOR};
pub use errors::sorted_json;
pub use finder::{TplinkFinder, destination, destinations};
pub use klap::Klap;
pub use tpap::Tpap;

/// Fills a buffer with random bytes; tests pass a fixed sequence to replay the vectors.
pub type Random = Box<dyn FnMut(&mut [u8]) + Send + Sync>;

pub fn system_random() -> Random {
    Box::new(|out: &mut [u8]| rand::fill(out))
}

/// The transports `WATTLARK_TRANSPORTS` names, in its order; empty means TPAP, then KLAP.
pub fn transports(names: &[String]) -> Result<Vec<NewTransport>, String> {
    if names.is_empty() {
        return Ok(vec![|| Box::new(Tpap::new()), || Box::new(Klap::new())]);
    }
    names
        .iter()
        .map(|name| match name.trim().to_ascii_lowercase().as_str() {
            "tpap" => Ok((|| Box::new(Tpap::new()) as _) as NewTransport),
            "klap" => Ok((|| Box::new(Klap::new()) as _) as NewTransport),
            other => Err(format!("unknown TP-Link transport `{other}` (tpap, klap)")),
        })
        .collect()
}
