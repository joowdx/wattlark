//! Owner login, shared by the API and the login page: at most 5 failures per address per
//! minute, counted before the password is checked (compat.md §5).

use std::net::IpAddr;

use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::http::StatusCode;
use laravel::rate_limit::{self, Limit};

use super::{Refusal, import};
use crate::models::User;

pub async fn attempt(
    auth: &Auth<User>,
    username: &str,
    password: &Password,
    ip: IpAddr,
) -> laravel::Result<User> {
    let key = format!("login:{ip}");
    let limit = Limit::per_minute(5);
    rate_limit::check(&key, limit).await??;
    import::owner_passwords::upgrade(username, password).await?;
    match auth.attempt(username, password).await {
        Ok(user) => {
            rate_limit::clear(&key).await?;
            Ok(user)
        }
        Err(_) => {
            rate_limit::hit(&key, limit).await?;
            Err(Refusal::error(
                StatusCode::UNAUTHORIZED,
                "bad_credentials",
                None,
                "wrong username or password",
            ))
        }
    }
}
