use laravel::http::{Next, Request, Response, StatusCode, middleware};

use crate::actions::Refusal;
use crate::http::api_errors;
use crate::models::User;

pub const NOT_FOR_ATTENDANTS: &str = "Not available for attendant accounts";

/// Closes the owner's screens and the whole `/api` to attendants (003 research R12). A web page
/// answers `403` on the `Error` page, which links an attendant to their counter.
#[middleware]
pub async fn owner_only(request: Request, next: Next) -> laravel::Result<Response> {
    let user = request.user::<User>().await?;
    if user.is_some_and(|u| u.is_attendant()) {
        if api_errors::is_api(&request) {
            return Err(Refusal::error(
                StatusCode::FORBIDDEN,
                "forbidden",
                None,
                NOT_FOR_ATTENDANTS,
            ));
        }
        laravel::abort!(403, "Not available for attendant accounts");
    }
    Ok(next.run(request).await)
}
