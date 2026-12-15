//! Requesting and deciding voids over HTTP, as the counter and the owner's list do.

use app::models::{Sale, VoidRequest};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

use super::Pos;

/// `user` (the owner) asks to void `sale` from the browser counter.
pub async fn request_void(
    app: &Application,
    user: &app::models::User,
    p: &Pos,
    sale: &Sale,
    reason: &str,
) -> TestResponse {
    app.post(format!("/sales/{}/void-requests", sale.id))
        .acting_as(user)
        .from(&p.counter())
        .form([("reason", reason)])
        .await
}

/// The owner answers `request` from the void list.
pub async fn decide(
    app: &Application,
    p: &Pos,
    request: &VoidRequest,
    outcome: &str,
    note: &str,
) -> TestResponse {
    app.post(format!("/void-requests/{}/decision", request.id))
        .acting_as(&p.owner)
        .from(&p.voids())
        .form([("outcome", outcome), ("note", note)])
        .await
}

/// The newest void request on `sale`.
pub async fn latest_request(sale: &Sale) -> VoidRequest {
    VoidRequest::query()
        .filter(VoidRequest::sale_id.eq(sale.id))
        .order_by(VoidRequest::ts_ms.desc())
        .order_by(VoidRequest::id.desc())
        .first()
        .await
        .unwrap()
        .expect("a void request")
}

impl Pos {
    pub fn voids(&self) -> String {
        self.path("/void-requests")
    }
}
