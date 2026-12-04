use laravel::prelude::*;
use laravel::str::Uuid;

use crate::http::resources::AuditEntryResource;
use crate::models::{AuditEntry, User};

#[laravel::query]
pub struct AuditQuery {
    #[default = 100]
    #[validate(min_value(1), max_value(500))]
    pub limit: u64,
    pub before: Option<Uuid>,
}

/// The audit log, newest first.
pub async fn index(
    _: Authenticated<User>,
    Query(q): Query<AuditQuery>,
) -> laravel::Result<Json<Vec<AuditEntryResource>>> {
    let entries = AuditEntry::page(q.limit, q.before).await?;
    Ok(Json(entries.into_iter().map(Into::into).collect()))
}
