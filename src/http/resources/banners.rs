//! The warnings shown above every owner screen: a broken audit chain, low storage, passwords
//! the meters refused, and a server that lost its network (009 R6).

use laravel::str::Uuid;
use serde::Serialize;

use super::ShopIconResource;
use crate::models::{
    Account, AccountStatus, Event, EventKind, GapCause, Meter, PasswordStatus, Shop,
};
use crate::services::storage::StorageMonitor;
use crate::services::{AuditGate, Clock, Drivers};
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
            banners.extend(refused_passwords(shop).await?);
            banners.extend(server_network(shop, now).await?);
        }
        Ok(banners)
    }
}

/// One warning for each password the meters refused: an account's, however many meters use it, or
/// a meter's own. Each leads to the field for a new one (022 AS2-7, AS2-8).
async fn refused_passwords(shop: Uuid) -> laravel::Result<Vec<Banner>> {
    let meters = Meter::query()
        .filter(Meter::shop_id.eq(shop))
        .order_by(Meter::created_ms)
        .get()
        .await?;
    let accounts = Account::query()
        .filter(Account::shop_id.eq(shop))
        .filter(Account::status.eq(AccountStatus::NeedsPassword))
        .order_by(Account::username)
        .get()
        .await?;
    let field = |meter: &Meter| format!("/shops/{shop}/meters#password-{}", meter.id);
    let mut banners = Vec::new();
    for account in accounts {
        let used_by = meters.iter().filter(|m| m.account_id == Some(account.id));
        let Some(meter) = used_by.max_by_key(|m| m.enabled) else {
            continue;
        };
        banners.push(Banner {
            kind: "needs_password",
            text: format!(
                "The meters refused the password of account {}, so its meters are not recording.",
                account.username
            ),
            href: Some(field(meter)),
        });
    }
    let drivers = laravel::resolve::<Drivers>().await?;
    let own = meters
        .iter()
        .filter(|m| m.enabled && m.password_status == PasswordStatus::NeedsPassword);
    banners.extend(own.map(|meter| Banner {
        kind: "needs_password",
        text: format!(
            "{} {} refused its password, so it is not recording.",
            drivers.called(&meter.driver, &meter.model),
            meter.mac
        ),
        href: Some(field(meter)),
    }));
    Ok(banners)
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
