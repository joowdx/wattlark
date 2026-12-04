//! The warnings shown above every owner screen: a broken audit chain, low storage, and accounts
//! whose password the plugs refused.

use laravel::str::Uuid;
use serde::Serialize;

use crate::models::{Account, AccountStatus, Shop};
use crate::services::storage::StorageMonitor;
use crate::services::{AuditGate, Clock};

#[derive(Debug, Serialize)]
pub struct Banner {
    pub kind: &'static str,
    pub text: String,
    pub href: String,
}

impl Banner {
    pub async fn current(shop: Option<Uuid>) -> laravel::Result<Vec<Banner>> {
        let mut banners = Vec::new();
        if !laravel::resolve::<AuditGate>().await?.ok() {
            banners.push(Banner {
                kind: "audit_broken",
                text: "The change history failed verification, so changes are refused.".into(),
                href: "/system".into(),
            });
        }
        let now = laravel::resolve::<dyn Clock>().await?.wall_ms();
        let storage = laravel::resolve::<StorageMonitor>()
            .await?
            .estimate(now)
            .await?;
        if storage.low {
            let text = match storage.days_left {
                Some(days) => format!(
                    "Storage is running low: about {} days of readings still fit on the disk.",
                    days.floor().max(0.0) as i64
                ),
                None => "Storage is running low.".into(),
            };
            banners.push(Banner {
                kind: "storage_low",
                text,
                href: "/system".into(),
            });
        }
        if let Some(shop) = shop {
            let refused = Account::query()
                .filter(Account::shop_id.eq(shop))
                .filter(Account::status.eq(AccountStatus::NeedsPassword))
                .order_by(Account::username)
                .get()
                .await?;
            banners.extend(refused.into_iter().map(|account| Banner {
                kind: "needs_password",
                text: format!(
                    "The plugs refused the password of account {}, so its plugs are not recording.",
                    account.username
                ),
                href: format!("/shops/{shop}/accounts#account-{}", account.id),
            }));
        }
        Ok(banners)
    }
}

/// `currentShop` and the shop switcher's `shops`.
#[derive(Debug, Serialize)]
pub struct ShopChoice {
    pub id: Uuid,
    pub name: String,
    pub time_zone: String,
}

impl From<&Shop> for ShopChoice {
    fn from(shop: &Shop) -> Self {
        Self {
            id: shop.id,
            name: shop.name.clone(),
            time_zone: shop.time_zone.clone(),
        }
    }
}
