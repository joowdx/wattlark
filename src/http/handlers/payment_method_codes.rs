//! The payment code of a method: drawn for the customer to scan (015 US2), and given or replaced by
//! the owner (US5, AS6-4).

use laravel::http::Response;
use laravel::inertia;
use laravel::prelude::*;

use crate::actions::payment_codes;
use crate::http::handlers::payment_methods;
use crate::http::requests::payment_codes::{CodeFilter, UpdateMethodCode};
use crate::models::{PaymentCode, PaymentMethod, User};
use crate::services::Clock;
use crate::support::payment_qr::drawing;

pub async fn show(
    _: Authenticated<User>,
    payment_method: PaymentMethod,
    Query(filter): Query<CodeFilter>,
) -> laravel::Result<Response> {
    let version = match filter.version {
        Some(id) => payment_method.version(id).await?.or_abort(404)?,
        None => payment_method.current().await?,
    };
    let code = PaymentCode::of(&version).await?.or_abort(404)?;
    let text = version.text_for(&code, filter.total()).or_abort(404)?;
    Ok(picture(&text))
}

pub async fn update(
    Authenticated(owner): Authenticated<User>,
    payment_method: PaymentMethod,
    clock: Inject<dyn Clock>,
    Valid(input): Valid<UpdateMethodCode>,
) -> laravel::Result<Redirect> {
    let saved = payment_codes::replace(
        owner.id,
        &payment_method,
        &input.code(),
        input.confirms_other_account(),
        clock.wall_ms(),
    )
    .await?;
    inertia::flash("success", format!("{} has its new code.", saved.name))?;
    inertia::flash("try_code", payment_method.id)?;
    Ok(redirect!(payment_methods::index, payment_method.shop_id))
}

/// `text` as a code to scan. It names an account and a total, so no browser keeps it.
pub(super) fn picture(text: &str) -> Response {
    drawing::svg(text)
        .with_header("content-type", "image/svg+xml")
        .with_header("cache-control", "no-store")
        .into_response()
}
