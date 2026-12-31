use std::path::{Path, PathBuf};

use laravel::config::Section;
use laravel::time::ExactDuration;

/// Settings of the shop server itself...
#[derive(Debug, Clone, Section)]
pub struct Wattlark {
    /// Directory holding the database; free space is measured on its file system (FR-031)...
    #[env("WATTLARK_DATA", default = "data")]
    pub data_dir: String,

    /// The master key that seals vendor passwords, kept outside the database...
    #[env("WATTLARK_KEY", default = "data/master.key")]
    pub key_path: String,

    /// Held while this server polls, so a second server refuses to (FR-011)...
    #[env("WATTLARK_LOCK", default = "data/wattlark.lock")]
    pub lock_path: String,

    /// TP-Link transports in the order they are tried; empty means TPAP, then KLAP...
    #[env("WATTLARK_TRANSPORTS", separator = ",")]
    pub transports: Vec<String>,

    /// How long after a shift closes a cycle that starts still counts in that shift (004 R3)...
    #[env("WATTLARK_RECONCILIATION_GRACE", minutes, default = 15)]
    pub reconciliation_grace: ExactDuration,

    /// Port of the TLS front the attendant app connects to (010 research R2)...
    #[env("WATTLARK_TLS_PORT", default = 8721)]
    pub tls_port: u16,

    /// Folder with the app that belongs to this server, for the devices to update (031 R1). The
    /// default is where the image and the package have it.
    #[env("WATTLARK_APP", default = "app")]
    pub app_dir: String,

    /// A check server: only simulated meters, and none of the network is asked (022)...
    #[env("WATTLARK_SIMULATED", default = false)]
    pub simulated: bool,
}

impl Wattlark {
    /// The certificate that tablets know the server by, and its key.
    pub fn identity_dir(&self) -> PathBuf {
        Path::new(&self.data_dir).join("tls")
    }

    /// Photos of receipts, one folder for each shop.
    pub fn photos_dir(&self) -> PathBuf {
        Path::new(&self.data_dir).join("receipt-photos")
    }

    /// Photos of what customers left, one folder for each shop (021).
    pub fn service_photos_dir(&self) -> PathBuf {
        Path::new(&self.data_dir).join("service-photos")
    }
}
