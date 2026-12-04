//! `POST /system/verify`: walks the change history again. It works while the history is broken,
//! so it is outside `audit_ok`; the result shows once on the System page.

use laravel::inertia;
use laravel::prelude::*;

use crate::http::handlers::system;
use crate::http::resources::VerifyResult;
use crate::models::User;
use crate::services::AuditGate;

pub async fn store(_: Authenticated<User>, gate: Inject<AuditGate>) -> laravel::Result<Redirect> {
    let result = VerifyResult::from(gate.verify().await?);
    inertia::flash("verify", result)?;
    Ok(Redirect::route(system::show, ()))
}
