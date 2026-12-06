//! A new password for an attendant (003 AS2-4); their sessions end at once.

use laravel::inertia;
use laravel::prelude::*;

use crate::actions::attendants;
use crate::http::handlers::attendants::{index, managed};
use crate::http::requests::attendants::UpdateAttendantPassword;
use crate::models::User;
use crate::services::Secret;

pub async fn update(
    Authenticated(owner): Authenticated<User>,
    user: User,
    Valid(input): Valid<UpdateAttendantPassword>,
) -> laravel::Result<Redirect> {
    let shop = managed(&user)?;
    attendants::set_password(owner.id, &user, Secret::new(input.password)).await?;
    inertia::flash("success", "Password changed.")?;
    Ok(redirect!(index, shop))
}
