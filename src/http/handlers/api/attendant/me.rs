use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::http::guards::current_session;
use crate::http::resources::AppMe;
use crate::models::{Phone, User};

pub async fn show(
    Authenticated(user): Authenticated<User>,
    request: Request,
) -> laravel::Result<Json<AppMe>> {
    let session = current_session(&request).await?;
    let phone = Phone::find_or_fail(session.phone_id).await?;
    Ok(Json(AppMe::load(&user, &phone).await?))
}
