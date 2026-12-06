//! Login, shared by the API and the login page: at most 5 failures per address per minute,
//! counted before the password is checked (compat.md §5). A disabled attendant fails like a wrong
//! password (003 research R11).

use std::net::IpAddr;

use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::http::StatusCode;
use laravel::rate_limit::{self, Limit};

use super::Refusal;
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
    match auth.validate(username, password).await? {
        Some(user) if user.enabled => {
            auth.login(&user).await?;
            rate_limit::clear(&key).await?;
            Ok(user)
        }
        _ => {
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
