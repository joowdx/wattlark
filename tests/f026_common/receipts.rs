//! Payments with a photo of their receipt, recorded as the app does.

use app::actions::sale_payments::{NewPayment, NewPhoto, NewReference};
use app::models::{LaterPayment, RefSource, Shift};

use super::f014::Floor;

/// Paid later by GCash in `shift`: `number` read from a photo, which says `amount_minor`.
pub async fn photographed(
    floor: &Floor<'_>,
    shift: &Shift,
    number: &str,
    amount_minor: Option<i64>,
) -> LaterPayment {
    let payment = NewPayment::Method {
        version: floor.p.gcash.id,
        reference: Some(NewReference {
            number: number.to_owned(),
            source: RefSource::Read,
            read: None,
        }),
        photo: Some(NewPhoto {
            sha256: "a".repeat(64),
            amount_minor,
        }),
    };
    let order = floor.sell_later(Some(shift), 1, 0).await;
    let taken = floor.takes(&floor.p.ana, shift, &order, payment).await;
    taken.unwrap()
}
