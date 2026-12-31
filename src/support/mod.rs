pub mod account_number;
pub mod app_version;
pub mod data_file;
pub mod disk_free_space;
pub mod fake;
pub mod instance_lock;
pub mod lan_http;
pub mod mac;
pub mod money;
pub mod network;
pub mod numbers;
pub mod os_net_diag;
pub mod os_networks;
pub mod parity;
pub mod payment_qr;
pub mod pictures;
pub mod qr;
pub mod reference;
pub mod shelly;
pub mod shop_picture;
pub mod shop_time;
pub mod shown_account;
pub mod tls_front;
pub mod tplink;
pub mod transaction;
pub mod typed_code;

use std::pin::Pin;

use sha2::{Digest, Sha256};

pub use account_number::account_number;
pub use mac::Mac;
pub use money::Money;
pub use network::Network;

/// The SHA-256 of `bytes`, in lower-case hexadecimal digits.
pub fn sha256_hex(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

/// Wall time in epoch milliseconds, the unit every stored time uses (data-model.md).
pub fn now_ms() -> i64 {
    laravel::now().timestamp().as_millisecond()
}

/// The future `make` gives, on the heap. It is made in here so that no room for it stays taken on the
/// caller's stack: the actions nest deep enough to fill a thread's.
#[inline(never)]
pub fn on_heap<'a, F>(
    make: impl FnOnce() -> F,
) -> Pin<Box<dyn Future<Output = F::Output> + Send + 'a>>
where
    F: Future + Send + 'a,
{
    Box::pin(make())
}
