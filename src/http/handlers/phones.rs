//! The shop's phones (010 US7): list, and revoke one, which ends its sessions at once.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::phones;
use crate::http::middleware::is_supported;
use crate::http::resources::PhoneRow;
use crate::models::{Phone, PhoneRecord, Shop, User};
use crate::services::{OfferedApp, releases, tablet_contact};
use crate::support::tls_front::{Identity, identity_dir};
use crate::support::{app_version, now_ms};

pub async fn index(
    _: Authenticated<User>,
    shop: Shop,
    app: Inject<OfferedApp>,
) -> laravel::Result<Page> {
    let mut missing = PhoneRecord::missing(shop.id).await?;
    let uncertain = PhoneRecord::uncertain(shop.id).await?;
    let mut away = tablet_contact::recent(shop.id).await?;
    let offered = app
        .get()
        .map(|app| app.code)
        .filter(|code| is_supported(*code));
    let now = now_ms();
    let phones: Vec<PhoneRow> = Phone::query()
        .filter(Phone::shop_id.eq(shop.id))
        .order_by(Phone::enrolled_ms)
        .get()
        .await?
        .into_iter()
        .map(|phone| {
            let missing = missing.remove(&phone.id).unwrap_or_default();
            let away = away.remove(&phone.id).unwrap_or_default();
            let uncertain = uncertain.get(&phone.id).copied().unwrap_or_default();
            PhoneRow::new(phone, missing, away, uncertain, offered, now)
        })
        .collect();
    let fingerprint = fingerprint()?;
    let newest_release = releases::newer().await?;
    let server_version = app_version::SERVER;
    let props = props! { phones, fingerprint, newest_release, server_version };
    Ok(inertia::render("Phones", props))
}

pub async fn destroy(
    Authenticated(owner): Authenticated<User>,
    phone: Phone,
) -> laravel::Result<Redirect> {
    phones::revoke(owner.id, &phone, now_ms()).await?;
    inertia::flash("success", format!("{} can no longer sign in.", phone.name))?;
    Ok(redirect!(index, phone.shop_id))
}

/// The shop certificate's fingerprint, made on first use so a phone can enrol before the front
/// has started.
pub fn fingerprint() -> laravel::Result<String> {
    let identity = Identity::load_or_create(&identity_dir()).map_err(laravel::Error::from)?;
    Ok(identity.fingerprint().to_owned())
}
