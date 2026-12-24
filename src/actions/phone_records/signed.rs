//! Who signed a record, and when it was made.

use laravel::str::Uuid;

use super::Sent;
use crate::actions::{Made, RecordId};
use crate::models::{Phone, PhoneRecord, PhoneSignIn, User};

/// When it was made (research R10): the server's time for an attendant who waits. Else the
/// tablet's, moved and marked when it is later than now or earlier than the record before.
pub(super) async fn made(phone: &Phone, sent: &Sent, attended: bool) -> laravel::Result<Made> {
    let mut made = Made::now();
    made.record = Some(RecordId {
        phone_id: phone.id,
        key: sent.key.clone(),
        seq: sent.seq,
        waited: !attended,
        accepted: None,
    });
    if !attended {
        let before = PhoneRecord::query()
            .filter(PhoneRecord::phone_id.eq(phone.id))
            .filter(PhoneRecord::seq.lt(sent.seq))
            .order_by(PhoneRecord::seq.desc())
            .first()
            .await?;
        let told = sent.made_ms.unwrap_or(made.arrived_ms);
        made.ms = before
            .map_or(told, |row| told.max(row.made_ms))
            .min(made.arrived_ms);
        made.certain = sent.time_certain && sent.made_ms == Some(made.ms);
    }
    Ok(made)
}

/// The sign-in the record names and its attendant: of this tablet, of the attendant it names, and
/// from before it was made (research R5).
pub(super) async fn signed_by(
    phone: &Phone,
    sent: &Sent,
    made: &Made,
) -> laravel::Result<Option<(PhoneSignIn, User)>> {
    let Some(id) = sent.sign_in_id else {
        return Ok(None);
    };
    let sign_in = PhoneSignIn::find(id).await?.filter(|s| {
        s.phone_id == phone.id
            && Some(s.user_id) == sent.attendant
            && (s.from_ms <= made.ms || !made.certain)
    });
    let Some(sign_in) = sign_in else {
        return Ok(None);
    };
    let user = User::find_or_fail(sign_in.user_id).await?;
    Ok(Some((sign_in, user)))
}

/// The attendant of the shop that the record names.
pub(super) async fn named_attendant(phone: &Phone, sent: &Sent) -> laravel::Result<Option<Uuid>> {
    let Some(id) = sent.attendant else {
        return Ok(None);
    };
    let user = User::find(id).await?;
    Ok(user
        .filter(|u| u.shop_id == Some(phone.shop_id))
        .map(|u| u.id))
}
