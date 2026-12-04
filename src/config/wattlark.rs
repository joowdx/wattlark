use laravel::config::Section;

/// Settings of the shop server itself...
#[derive(Debug, Clone, Section)]
pub struct Wattlark {
    /// The master key that seals vendor passwords, kept outside the database...
    #[env("WATTLARK_KEY", default = "data/master.key")]
    pub key_path: String,

    /// Held while this server polls, so a second server refuses to (FR-011)...
    #[env("WATTLARK_LOCK", default = "data/wattlark.lock")]
    pub lock_path: String,

    /// TP-Link transports in the order they are tried; empty means TPAP, then KLAP...
    #[env("WATTLARK_TRANSPORTS", separator = ",")]
    pub transports: Vec<String>,
}
