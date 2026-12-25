//! Shelly meters of the second generation and later on the LAN: what they say they are, their
//! digest sign-in, their status, and the question that finds them.

mod digest;
mod driver;
mod finder;
mod models;
mod status;

use std::time::Duration;

use serde_json::Value;

pub use driver::ShellyDriver;
pub use finder::ShellyFinder;

use crate::services::DriverError;
use crate::support::lan_http::{self, HttpError, Reply};

const DRIVER: &str = "shelly";
const MAKER: &str = "Shelly";

/// Every request that is ever sent to a Shelly. Neither can switch it or change a setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ask {
    /// What it is. Needs no sign-in.
    About,
    Status,
}

impl Ask {
    fn path(self) -> &'static str {
        match self {
            Self::About => "/shelly",
            Self::Status => "/rpc/Shelly.GetStatus",
        }
    }

    fn url(self, host: &str) -> String {
        format!("http://{host}{}", self.path())
    }

    async fn send(
        self,
        host: &str,
        sign_in: Option<&str>,
        time: Duration,
    ) -> Result<Reply, HttpError> {
        let headers: Vec<_> = sign_in.map(|s| ("authorization", s)).into_iter().collect();
        lan_http::get(&self.url(host), &headers, time).await
    }
}

fn json(body: &[u8]) -> Result<Value, DriverError> {
    serde_json::from_slice(body)
        .map_err(|e| DriverError::Protocol(format!("the answer is not JSON: {e}")))
}
