use serde::Serialize;

use crate::http::middleware::is_supported;
use crate::services::app_package::AppPackage;
use crate::support::app_version;

/// What an app may become with this server (031 contracts/attendant-api.md).
#[derive(Debug, Serialize)]
pub struct AppAnswer {
    pub server: Version,
    pub offer: Option<Offer>,
    /// Only one that is newer than the server.
    pub newest_release: Option<Version>,
}

#[derive(Debug, Serialize)]
pub struct Version {
    pub version: String,
    pub code: i64,
}

#[derive(Debug, Serialize)]
pub struct Offer {
    #[serde(flatten)]
    pub version: Version,
    pub supported: bool,
    pub size: u64,
    pub sha256: String,
    pub certificate: String,
    pub whats_new: Vec<String>,
}

impl AppAnswer {
    pub fn new(app: Option<&AppPackage>, newest_release: Option<String>) -> Self {
        Self {
            server: Version::named(app_version::SERVER),
            offer: app.map(Offer::from),
            newest_release: newest_release.as_deref().map(Version::named),
        }
    }
}

impl Version {
    fn named(name: &str) -> Self {
        Self {
            version: name.to_owned(),
            code: app_version::code_of(name).unwrap_or_default(),
        }
    }
}

impl From<&AppPackage> for Offer {
    fn from(app: &AppPackage) -> Self {
        Self {
            version: Version::named(&app.version),
            supported: is_supported(app.code),
            size: app.size,
            sha256: app.sha256.clone(),
            certificate: app.certificate.clone(),
            whats_new: app.whats_new.clone(),
        }
    }
}
