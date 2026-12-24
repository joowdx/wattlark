//! Signing an attendant in and out on a shop phone (010 AS1-1, AS7-2 to AS7-4). The 003 login
//! throttle applies, keyed by username and address; a refused role or shop is told apart only
//! after the password matched.

use std::net::IpAddr;

use laravel::hash::{self, Password};
use laravel::model::create;
use laravel::rate_limit::{self, Limit};
use laravel::str::Uuid;

use super::Refusal;
use crate::models::{EndReason, Phone, PhoneSession, PhoneSignIn, SignInEnd, User, token_hash};
use crate::support::transaction;

pub struct SignedIn {
    pub session: PhoneSession,
    pub token: String,
    pub user: User,
    /// Opens a session again without the password; the tablet keeps it sealed (013 research R6).
    pub sign_in_key: String,
}

pub async fn sign_in(
    phone: &Phone,
    username: &str,
    password: &Password,
    ip: IpAddr,
    now_ms: i64,
) -> laravel::Result<SignedIn> {
    let key = format!("login:{}|{ip}", username.to_lowercase());
    let limit = Limit::per_minute(5);
    rate_limit::check(&key, limit).await??;
    let user = User::query()
        .filter(User::username.eq(username.to_owned()))
        .first()
        .await?;
    let user = match user {
        Some(u) if u.enabled && hash::check(password, &u.password).await => u,
        _ => {
            rate_limit::hit(&key, limit).await?;
            return Err(Refusal::unauthorized(
                "bad_credentials",
                "wrong username or password",
            ));
        }
    };
    rate_limit::clear(&key).await?;
    if !user.is_attendant() {
        return Err(Refusal::forbidden(
            "owner_account",
            "the owner uses the browser, not the app",
        ));
    }
    if user.shop_id != Some(phone.shop_id) {
        return Err(Refusal::forbidden(
            "wrong_shop",
            "this account works in another shop",
        ));
    }
    let sign_in_key = laravel::str::random(48);
    let (session, token) = transaction::write(async || {
        PhoneSignIn::end_on(phone.id, user.id, SignInEnd::Renewed, now_ms).await?;
        let sign_in = create!(PhoneSignIn {
            shop_id: phone.shop_id,
            phone_id: phone.id,
            user_id: user.id,
            key_hash: token_hash(&sign_in_key),
            from_ms: now_ms,
        })
        .await?;
        open(&sign_in, now_ms).await
    })
    .await?;
    Ok(SignedIn {
        session,
        token,
        user,
        sign_in_key,
    })
}

/// A session for an attendant whom the tablet signed in without the server, by the key that their
/// password opened (013 research R6).
pub async fn resume(
    phone: &Phone,
    id: Uuid,
    sign_in_key: String,
    ip: IpAddr,
    now_ms: i64,
) -> laravel::Result<SignedIn> {
    let key = format!("resume:{}|{ip}", phone.id);
    let limit = Limit::per_minute(5);
    rate_limit::check(&key, limit).await??;
    let named = PhoneSignIn::find(id).await?.filter(|sign_in| {
        sign_in.phone_id == phone.id && sign_in.key_hash == token_hash(&sign_in_key)
    });
    let Some(sign_in) = named else {
        rate_limit::hit(&key, limit).await?;
        return Err(Refusal::unauthorized("bad_credentials", "sign in again"));
    };
    if let Some(reason) = sign_in.end_reason {
        return Err(Refusal::unauthorized(reason.told(), "sign in again"));
    }
    let user = User::find_or_fail(sign_in.user_id).await?;
    let (session, token) = transaction::write(async || open(&sign_in, now_ms).await).await?;
    Ok(SignedIn {
        session,
        token,
        user,
        sign_in_key,
    })
}

/// The tablet's one session, in place of the one before.
async fn open(sign_in: &PhoneSignIn, now_ms: i64) -> laravel::Result<(PhoneSession, String)> {
    PhoneSession::end_on_phone(sign_in.phone_id, EndReason::Replaced, now_ms).await?;
    let token = laravel::str::random(48);
    let session = create!(PhoneSession {
        shop_id: sign_in.shop_id,
        phone_id: sign_in.phone_id,
        user_id: sign_in.user_id,
        sign_in_id: Some(sign_in.id),
        token_hash: token_hash(&token),
        started_ms: now_ms,
        last_active_ms: now_ms,
    })
    .await?;
    Ok((session, token))
}

pub async fn sign_out(session: &PhoneSession, now_ms: i64) -> laravel::Result<()> {
    PhoneSession::end(session.id, EndReason::SignedOut, now_ms).await
}
