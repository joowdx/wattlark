use laravel::str::Uuid;
use serde::Serialize;

use crate::models::{Account, AccountStatus, Vendor};

/// `account = {id, shop_id, vendor, login, status, password_set_ms}` and nothing of the
/// password (001 FR-006).
#[derive(Debug, Serialize)]
pub struct AccountResource {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub vendor: Vendor,
    pub username: String,
    pub status: AccountStatus,
    pub password_set_ms: i64,
}

impl From<Account> for AccountResource {
    fn from(account: Account) -> Self {
        Self {
            id: account.id,
            shop_id: account.shop_id,
            vendor: account.vendor,
            username: account.username,
            status: account.status,
            password_set_ms: account.password_set_ms,
        }
    }
}
