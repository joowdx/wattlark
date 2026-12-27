use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::ValidRequest;
use serde::Serialize;

use crate::actions::contacts::{self, Contact};
use crate::actions::phone_records;
use crate::http::guards::{PhoneTokens, SessionState, app_version, session_state};
use crate::http::requests::contacts::StoreContact;
use crate::models::{PaymentMethodVersion, Phone, PhoneSignIn, Shop};
use crate::services::{AuditGate, QueueNews};
use crate::support::now_ms;

const NONE: &str = "none";
const LIVE: &str = "live";

#[derive(Serialize)]
pub struct Standing {
    through: i64,
    revoked: bool,
    sign_in: &'static str,
    session: &'static str,
    recording: bool,
    /// Another than the kept list's: the app asks for the payment methods (015 research R7).
    methods_revision: i64,
    /// As that of `GET /queue` and of `GET /released-orders` (014 research R16).
    queue_revision: i64,
    released_revision: i64,
    /// Another than that of the kept price list: the app reads it again (028 research R11).
    setup_revision: i64,
}

pub async fn store(
    gate: Inject<AuditGate>,
    news: Inject<QueueNews>,
    input: ValidRequest<StoreContact>,
) -> laravel::Result<Json<Standing>> {
    let request = input.request();
    let phone = PhoneTokens::phone_or_revoked(request).await?;
    let now = now_ms();
    let contact = Contact {
        waiting: input.waiting,
        on_screen: input.on_screen,
        app_version: app_version(request),
    };
    contacts::record(&phone, contact, now).await?;
    let session = match session_state(request, now).await? {
        SessionState::Live(session) if session.phone_id == phone.id => LIVE,
        SessionState::Ended(on, reason) if on == phone.id => reason.code(),
        _ => NONE,
    };
    Ok(Json(Standing {
        through: phone_records::last_seq(phone.id).await?,
        revoked: phone.is_revoked(),
        sign_in: sign_in_state(&phone, input.sign_in_id).await?,
        session,
        recording: gate.ok(),
        methods_revision: PaymentMethodVersion::revision(phone.shop_id).await?,
        queue_revision: news.revision(phone.shop_id),
        released_revision: news.released_revision(phone.shop_id),
        setup_revision: Shop::setup_revision(phone.shop_id).await?,
    }))
}

async fn sign_in_state(phone: &Phone, id: Option<Uuid>) -> laravel::Result<&'static str> {
    let Some(id) = id else {
        return Ok(NONE);
    };
    let sign_in = PhoneSignIn::find(id).await?;
    Ok(match sign_in.filter(|s| s.phone_id == phone.id) {
        None => NONE,
        Some(sign_in) => sign_in.end_reason.map_or(LIVE, |reason| reason.told()),
    })
}
