pub mod account_number;
pub mod data_file;
pub mod disk_free_space;
pub mod fake;
pub mod instance_lock;
pub mod lan_http;
pub mod lan_scanner;
pub mod mac;
pub mod money;
pub mod numbers;
pub mod os_net_diag;
pub mod parity;
pub mod payment_qr;
pub mod pictures;
pub mod qr;
pub mod shelly;
pub mod shop_picture;
pub mod shop_time;
pub mod tls_front;
pub mod tplink;
pub mod transaction;

use sha2::{Digest, Sha256};

pub use account_number::account_number;
pub use mac::Mac;
pub use money::Money;

/// The SHA-256 of `bytes`, in lower-case hexadecimal digits.
pub fn sha256_hex(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

/// Wall time in epoch milliseconds, the unit every stored time uses (data-model.md).
pub fn now_ms() -> i64 {
    laravel::now().timestamp().as_millisecond()
}
