use laravel::http::{Next, Request, Response, StatusCode, middleware};
use laravel::prelude::Inject;

use crate::actions::Refusal;
use crate::services::AuditGate;

/// Refuses configuration writes while the audit chain is broken (001 research R10).
#[middleware]
pub async fn audit_ok(
    gate: Inject<AuditGate>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    if !gate.ok() {
        return Err(Refusal::error(
            StatusCode::SERVICE_UNAVAILABLE,
            "audit_broken",
            None,
            "the audit log failed verification; configuration changes are refused",
        ));
    }
    Ok(next.run(request).await)
}
