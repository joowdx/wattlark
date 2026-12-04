//! TODO(T029-T033): web handler stub.

use laravel::http::StatusCode;

#[laravel::auth::page(home)]
pub async fn show() -> StatusCode {
    StatusCode::NOT_IMPLEMENTED
}
