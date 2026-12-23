//! Bearer tokens on the attendant API (010 research R1). A phone proves itself with its device
//! token; an attendant signed in on it, with a session token. Both are stored only as hashes.

use laravel::auth::RequestGuard;
use laravel::container::singleton;
use laravel::prelude::*;

use crate::actions::Refusal;
use crate::models::{EndReason, IDLE_LIMIT_MS, Phone, PhoneSession, User};
use crate::support::now_ms;

pub const APP_HEADER: &str = "x-wattlark-app";
pub const PHONE_HEADER: &str = "x-wattlark-phone";

/// The attendant signed in on the phone. A session that has ended answers with its reason, so
/// the app can say why; one past the idle limit ends here as `idle`.
#[singleton]
pub struct AttendantTokens;

impl RequestGuard for AttendantTokens {
    type User = User;

    async fn user(&self, request: &Request) -> laravel::Result<Option<User>> {
        let Some(session) = live_session(request).await? else {
            return Ok(None);
        };
        User::find(session.user_id).await
    }
}

/// The same attendant for reads the app repeats by itself: checked alike, but not stamped as in
/// use, so a phone left on the Sell screen still reaches the idle limit (010 research R18).
#[singleton]
pub struct WatchingTokens;

impl RequestGuard for WatchingTokens {
    type User = User;

    async fn user(&self, request: &Request) -> laravel::Result<Option<User>> {
        let Some(session) = checked_session(request, now_ms()).await? else {
            return Ok(None);
        };
        User::find(session.user_id).await
    }
}

/// The request's session, checked and stamped as in use; `None` for a missing or unknown token.
pub async fn live_session(request: &Request) -> laravel::Result<Option<PhoneSession>> {
    let now = now_ms();
    let Some(session) = checked_session(request, now).await? else {
        return Ok(None);
    };
    session.touch(app_version(request), now).await?;
    Ok(Some(session))
}

async fn checked_session(request: &Request, now: i64) -> laravel::Result<Option<PhoneSession>> {
    let Some(token) = request.bearer_token() else {
        return Ok(None);
    };
    let Some(session) = PhoneSession::by_token(token).await? else {
        return Ok(None);
    };
    if let Some(reason) = session.end_reason {
        return Err(ended(reason));
    }
    let phone = Phone::find_or_fail(session.phone_id).await?;
    let user = User::find_or_fail(session.user_id).await?;
    let reason = if phone.is_revoked() {
        Some(EndReason::Revoked)
    } else if !user.enabled || !user.is_attendant() || user.shop_id != Some(phone.shop_id) {
        Some(EndReason::Disabled)
    } else if now - session.last_active_ms >= IDLE_LIMIT_MS {
        Some(EndReason::Idle)
    } else {
        None
    };
    if let Some(reason) = reason {
        PhoneSession::end(session.id, reason, now).await?;
        return Err(ended(reason));
    }
    Ok(Some(session))
}

/// The session behind an authenticated attendant request, after [`AttendantTokens`] passed it.
pub async fn current_session(request: &Request) -> laravel::Result<PhoneSession> {
    let token = request.bearer_token().unwrap_or_default();
    PhoneSession::by_token(token)
        .await?
        .ok_or_else(|| Refusal::unauthorized("no_session", "sign in again"))
}

/// The enrolled phone named by `X-Wattlark-Phone`, refused `not_enrolled` if unknown or revoked.
pub struct PhoneTokens;

impl PhoneTokens {
    pub async fn phone(request: &Request) -> laravel::Result<Phone> {
        let phone = match request.header(PHONE_HEADER) {
            Some(token) => Phone::by_token(token).await?,
            None => None,
        };
        phone.filter(|p| !p.is_revoked()).ok_or_else(|| {
            Refusal::unauthorized("not_enrolled", "this phone is not enrolled with the shop")
        })
    }
}

/// The app's version code from `X-Wattlark-App`, if it sent a number.
pub fn app_version(request: &Request) -> Option<i64> {
    request.header(APP_HEADER)?.trim().parse().ok()
}

fn ended(reason: EndReason) -> laravel::Error {
    let message = match reason {
        EndReason::SignedOut => "signed out",
        EndReason::Idle => "signed out after 15 minutes without use",
        EndReason::ShiftClosed => "the shift was closed",
        EndReason::Disabled => "this account can no longer sign in here",
        EndReason::PasswordReset => "the password was reset",
        EndReason::Revoked => "this phone was removed from the shop",
    };
    Refusal::unauthorized(reason.code(), message)
}
