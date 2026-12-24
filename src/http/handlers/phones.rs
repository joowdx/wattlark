//! The shop's phones (010 US7): list, and revoke one, which ends its sessions at once.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::phones;
use crate::http::resources::PhoneRow;
use crate::models::{Phone, PhoneRecord, Shop, User};
use crate::support::now_ms;
use crate::support::tls_front::{Identity, identity_dir};

pub async fn index(_: Authenticated<User>, shop: Shop) -> laravel::Result<Page> {
    let mut missing = PhoneRecord::missing(shop.id).await?;
    let phones: Vec<PhoneRow> = Phone::query()
        .filter(Phone::shop_id.eq(shop.id))
        .order_by(Phone::enrolled_ms)
        .get()
        .await?
        .into_iter()
        .map(|phone| {
            let missing = missing.remove(&phone.id).unwrap_or_default();
            PhoneRow::new(phone, missing)
        })
        .collect();
    let fingerprint = fingerprint()?;
    Ok(inertia::render("Phones", props! { phones, fingerprint }))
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
