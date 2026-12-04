//! TODO(T029-T033): web handler stub.

use laravel::http::StatusCode;

#[laravel::auth::page(login)]
pub async fn create() -> StatusCode {
    StatusCode::NOT_IMPLEMENTED
}

pub async fn store() -> StatusCode {
    StatusCode::NOT_IMPLEMENTED
}

pub async fn destroy() -> StatusCode {
    StatusCode::NOT_IMPLEMENTED
}
