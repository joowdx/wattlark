//! Contract for a TP-Link session protocol (KLAP, TPAP). The driver tries them in the order
//! `config/wattlark.rs` gives, so a new protocol is one new implementation (constitution VII: O).

use async_trait::async_trait;

use crate::services::plug_driver::{Credentials, DriverError};

#[async_trait]
pub trait Transport: Send {
    /// Protocol name as used in `WATTLARK_TRANSPORTS` (`tpap`, `klap`).
    fn name(&self) -> &'static str;
    /// Authenticates against the device at `ip` and keeps the session.
    async fn handshake(&mut self, ip: &str, credentials: &Credentials) -> Result<(), DriverError>;
    /// Sends one request in the established session and returns the decrypted response.
    async fn request(&mut self, body: &[u8]) -> Result<Vec<u8>, DriverError>;
}
