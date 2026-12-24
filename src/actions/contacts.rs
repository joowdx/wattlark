//! A tablet telling the server that it is there (013 research R15). What the owner sees as offline is
//! a tablet whose next contact is overdue; the time it was away is kept once it is back.

use laravel::model::create;

use crate::models::{Phone, PhoneStretch};
use crate::support::transaction;

const DUE_ON_SCREEN_MS: i64 = 60_000;
const DUE_IN_BACKGROUND_MS: i64 = 35 * 60_000;

pub struct Contact {
    /// Records waiting on the tablet.
    pub waiting: i64,
    pub on_screen: bool,
    pub app_version: Option<i64>,
}

pub async fn record(phone: &Phone, contact: Contact, now_ms: i64) -> laravel::Result<()> {
    let due = now_ms
        + if contact.on_screen {
            DUE_ON_SCREEN_MS
        } else {
            DUE_IN_BACKGROUND_MS
        };
    transaction::write(async || {
        let phone = Phone::find_or_fail(phone.id).await?;
        if let (Some(from_ms), Some(missed)) = (phone.last_seen_ms, phone.contact_due_ms)
            && now_ms > missed
        {
            create!(PhoneStretch {
                shop_id: phone.shop_id,
                phone_id: phone.id,
                from_ms: from_ms,
                to_ms: now_ms,
            })
            .await?;
        }
        let (waiting, version) = (contact.waiting, contact.app_version);
        phone.contacted(waiting, version, due, now_ms).await
    })
    .await
}
