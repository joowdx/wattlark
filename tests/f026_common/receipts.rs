//! Payments with a photo of their receipt, recorded as the app does.

use app::actions::sale_payments::{NewPayment, NewPhoto, NewReference};
use app::models::{LaterPayment, RefSource, Shift};
use app::support::sha256_hex;

use super::f014::Floor;

/// Paid later by GCash in `shift`: `number` read from a photo, which says `amount_minor`.
pub async fn photographed(
    floor: &Floor<'_>,
    shift: &Shift,
    number: &str,
    amount_minor: Option<i64>,
) -> LaterPayment {
    let photo = NewPhoto {
        sha256: sha256_hex(number.as_bytes()),
        amount_minor,
        receipt: None,
    };
    read_from(floor, shift, number, photo).await
}

/// The same with all that `photo` says.
pub async fn read_from(
    floor: &Floor<'_>,
    shift: &Shift,
    number: &str,
    photo: NewPhoto,
) -> LaterPayment {
    let payment = NewPayment::Method {
        version: floor.p.gcash.id,
        reference: Some(NewReference {
            number: number.to_owned(),
            source: RefSource::Read,
            read: None,
        }),
        photo: Some(photo),
    };
    let order = floor.sell_later(Some(shift), 1, 0).await;
    let taken = floor.takes(&floor.p.ana, shift, &order, payment).await;
    taken.unwrap()
}
