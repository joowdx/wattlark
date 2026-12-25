//! The warnings shown above every owner screen: a broken audit chain, low storage, accounts whose
//! password the meters refused, and a server that lost its network (009 R6).

use laravel::str::Uuid;
use serde::Serialize;

use super::ShopIconResource;
use crate::models::{Account, AccountStatus, Event, EventKind, GapCause, Shop};
use crate::services::storage::StorageMonitor;
use crate::services::{AuditGate, Clock};
use crate::support::shop_time;

#[derive(Debug, Serialize)]
pub struct Banner {
    pub kind: &'static str,
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub href: Option<String>,
}

impl Banner {
    pub async fn current(shop: Option<Uuid>) -> laravel::Result<Vec<Banner>> {
        let mut banners = Vec::new();
        if !laravel::resolve::<AuditGate>().await?.ok() {
            banners.push(Banner {
                kind: "audit_broken",
                text: "The change history failed verification, so changes are refused.".into(),
                href: Some("/system".into()),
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
                href: Some("/system".into()),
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
                    "The meters refused the password of account {}, so its meters are not recording.",
                    account.username
                ),
                href: Some(format!("/shops/{shop}/meters#account-{}", account.id)),
            }));
            banners.extend(server_network(shop, now).await?);
        }
        Ok(banners)
    }
}

/// One notice for the shop while the server itself cannot read any meter, from the earliest open
/// gap with a server-side cause.
async fn server_network(shop: Uuid, now_ms: i64) -> laravel::Result<Option<Banner>> {
    let gap = Event::query()
        .filter(Event::shop_id.eq(shop))
        .filter(Event::kind.eq(EventKind::Gap))
        .filter(Event::ended_ms.is_null())
        .filter(Event::cause.is_in([GapCause::ServerOffline, GapCause::RouterUnreachable]))
        .order_by(Event::started_ms)
        .first()
        .await?;
    let Some(gap) = gap else {
        return Ok(None);
    };
    let Some(zone) = Shop::find(shop).await?.map(|s| s.time_zone) else {
        return Ok(None);
    };
    let at = shop_time::clock_text(gap.started_ms, now_ms, &zone)?;
    let text = match gap.cause {
        Some(GapCause::RouterUnreachable) => format!(
            "The server cannot reach the router since {at}; no machine can be read. Check the router and the server's cable."
        ),
        _ => format!(
            "The server lost its network at {at}; no machine can be read. Check the server's cable or Wi-Fi."
        ),
    };
    Ok(Some(Banner {
        kind: "server_network",
        text,
        href: None,
    }))
}

/// `currentShop` and the shop switcher's `shops`.
#[derive(Debug, Serialize)]
pub struct ShopChoice {
    pub id: Uuid,
    pub name: String,
    pub time_zone: String,
    pub icon: Option<ShopIconResource>,
}

impl ShopChoice {
    pub fn new(shop: &Shop, icon: Option<ShopIconResource>) -> Self {
        Self {
            id: shop.id,
            name: shop.name.clone(),
            time_zone: shop.time_zone.clone(),
            icon,
        }
    }
}
