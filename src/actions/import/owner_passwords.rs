//! The old server stored the owner's password as argon2id (US3-AS4); the framework's guard checks
//! bcrypt only. An imported hash is verified here once, at sign-in, and replaced by the
//! framework's own hash, so the guard then signs the owner in as usual and argon2 is never
//! consulted again.

use argon2::Argon2;
use argon2::password_hash::{PasswordHash, PasswordVerifier};
use laravel::hash::Password;
use laravel::model::update;

use crate::models::User;

const ARGON2: &str = "$argon2";

/// Whether `password` matches an argon2 PHC string.
pub fn verifies(phc: &str, password: &str) -> bool {
    PasswordHash::new(phc).is_ok_and(|hash| {
        Argon2::default()
            .verify_password(password.as_bytes(), &hash)
            .is_ok()
    })
}

/// Rehashes the login's imported argon2 hash when `password` matches it. Anything else is left
/// for the guard to check and refuse.
pub async fn upgrade(username: &str, password: &Password) -> laravel::Result<()> {
    let Some(user) = User::query()
        .filter(User::username.eq(username))
        .first()
        .await?
    else {
        return Ok(());
    };
    if !user.password.as_str().starts_with(ARGON2) {
        return Ok(());
    }
    let (phc, plain) = (
        user.password.as_str().to_owned(),
        password.as_str().to_owned(),
    );
    if !laravel::task::spawn_blocking(move || verifies(&phc, &plain)).await? {
        return Ok(());
    }
    let hash = laravel::hash::make(password.as_str()).await?;
    update!(User::query().filter(User::id.eq(user.id)) { password: hash }).await?;
    Ok(())
}
