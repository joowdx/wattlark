//! Bearer tokens on the attendant API (010 research R1). A phone proves itself with its device
//! token; an attendant signed in on it, with a session token. Both are stored only as hashes.

use laravel::auth::RequestGuard;
use laravel::container::singleton;
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::actions::Refusal;
use crate::models::{EndReason, Phone, PhoneSession, User};
use crate::support::now_ms;

pub const APP_HEADER: &str = "x-wattlark-app";
pub const PHONE_HEADER: &str = "x-wattlark-phone";

/// The attendant signed in on the phone. A session that has ended answers with its reason, so
/// the app can say why. Nothing ends a session by time (013 US5).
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
/// use, so `last_active_ms` tells when the attendant last did something (010 research R18).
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
    match session_state(request, now).await? {
        SessionState::None => Ok(None),
        SessionState::Live(session) => Ok(Some(*session)),
        SessionState::Ended(_, reason) => Err(ended(reason)),
    }
}

/// How the session of the request's bearer token stands.
pub enum SessionState {
    /// No token, or an unknown one.
    None,
    Live(Box<PhoneSession>),
    /// The phone it was on, and why it ended.
    Ended(Uuid, EndReason),
}

pub async fn session_state(request: &Request, now: i64) -> laravel::Result<SessionState> {
    let Some(token) = request.bearer_token() else {
        return Ok(SessionState::None);
    };
    let Some(session) = PhoneSession::by_token(token).await? else {
        return Ok(SessionState::None);
    };
    if let Some(reason) = session.end_reason {
        return Ok(SessionState::Ended(session.phone_id, reason));
    }
    let phone = Phone::find_or_fail(session.phone_id).await?;
    let user = User::find_or_fail(session.user_id).await?;
    let reason = if phone.is_revoked() {
        Some(EndReason::Revoked)
    } else if !user.enabled || !user.is_attendant() || user.shop_id != Some(phone.shop_id) {
        Some(EndReason::Disabled)
    } else {
        None
    };
    if let Some(reason) = reason {
        PhoneSession::end(session.id, reason, now).await?;
        return Ok(SessionState::Ended(session.phone_id, reason));
    }
    Ok(SessionState::Live(Box::new(session)))
}

/// The session behind an authenticated attendant request, after [`AttendantTokens`] passed it.
pub async fn current_session(request: &Request) -> laravel::Result<PhoneSession> {
    let token = request.bearer_token().unwrap_or_default();
    PhoneSession::by_token(token)
        .await?
        .ok_or_else(|| Refusal::unauthorized("no_session", "sign in again"))
}

/// The session of the attendant who waits for a record's answer, live and on `phone`. Not stamped as
/// in use: the app sends by itself too (013 contracts/device-records.md).
pub async fn session_on(request: &Request, phone: &Phone) -> laravel::Result<PhoneSession> {
    checked_session(request, now_ms())
        .await?
        .filter(|session| session.phone_id == phone.id)
        .ok_or_else(|| Refusal::unauthorized("no_session", "sign in again"))
}

/// The enrolled phone named by `X-Wattlark-Phone`, refused `not_enrolled` if unknown or revoked.
pub struct PhoneTokens;

impl PhoneTokens {
    pub async fn phone(request: &Request) -> laravel::Result<Phone> {
        let phone = Self::phone_or_revoked(request).await?;
        if phone.is_revoked() {
            return Err(not_enrolled());
        }
        Ok(phone)
    }

    /// Also a phone removed from the shop, which may still deliver what it holds (013 R5).
    pub async fn phone_or_revoked(request: &Request) -> laravel::Result<Phone> {
        let phone = match request.header(PHONE_HEADER) {
            Some(token) => Phone::by_token(token).await?,
            None => None,
        };
        phone.ok_or_else(not_enrolled)
    }
}

fn not_enrolled() -> laravel::Error {
    Refusal::unauthorized("not_enrolled", "this device is not enrolled with the shop")
}

/// The app's version code from `X-Wattlark-App`, if it sent a number.
pub fn app_version(request: &Request) -> Option<i64> {
    request.header(APP_HEADER)?.trim().parse().ok()
}

fn ended(reason: EndReason) -> laravel::Error {
    let message = match reason {
        EndReason::SignedOut => "signed out",
        EndReason::Replaced => "someone else signed in on this device",
        EndReason::ShiftClosed => "the shift was closed",
        EndReason::Disabled => "this account can no longer sign in here",
        EndReason::PasswordReset => "the password was reset",
        EndReason::Revoked => "this device was removed from the shop",
    };
    Refusal::unauthorized(reason.code(), message)
}
