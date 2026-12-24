pub mod disk_free_space;
pub mod fake;
pub mod instance_lock;
pub mod lan_scanner;
pub mod mac;
pub mod money;
pub mod os_net_diag;
pub mod parity;
pub mod qr;
pub mod shop_time;
pub mod tls_front;
pub mod tplink;
pub mod transaction;

pub use mac::Mac;
pub use money::Money;

/// Wall time in epoch milliseconds, the unit every stored time uses (data-model.md).
pub fn now_ms() -> i64 {
    laravel::now().timestamp().as_millisecond()
}
