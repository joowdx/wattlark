//! Contract for a TP-Link session protocol (KLAP, TPAP). The driver tries them in the order
//! `config/wattlark.rs` gives, so a new protocol is one new implementation (constitution VII: O).

use async_trait::async_trait;

use crate::services::meter_driver::DriverError;
use crate::services::secret_box::Secret;

/// The account a session is opened with. The password stays a [`Secret`].
#[derive(Clone)]
pub struct Credentials {
    pub username: String,
    pub password: Secret,
}

/// How a handshake ended when it did not fail.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Handshake {
    Established,
    /// The device does not speak this protocol; the driver tries the next one.
    NotOffered,
}

#[async_trait]
pub trait Transport: Send + Sync {
    /// Protocol name as used in `WATTLARK_TRANSPORTS` (`tpap`, `klap`).
    fn name(&self) -> &'static str;
    /// Authenticates against the device at `ip` (`host` or `host:port`) and keeps the session.
    async fn handshake(
        &mut self,
        ip: &str,
        credentials: &Credentials,
    ) -> Result<Handshake, DriverError>;
    /// Sends one request in the established session and returns the decrypted response.
    async fn request(&mut self, body: &[u8]) -> Result<Vec<u8>, DriverError>;
}
