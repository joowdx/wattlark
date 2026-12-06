//! `POST /void-requests/{void_request}/decision`: the owner approves or rejects a void (003 AS3-2,
//! AS3-3).

use laravel::inertia;
use laravel::prelude::*;

use crate::actions::void_decisions;
use crate::http::requests::voids::StoreVoidDecision;
use crate::models::{Outcome, User, VoidRequest};
use crate::services::Clock;

pub async fn store(
    Authenticated(user): Authenticated<User>,
    request: VoidRequest,
    clock: Inject<dyn Clock>,
    Valid(input): Valid<StoreVoidDecision>,
) -> laravel::Result<Redirect> {
    void_decisions::decide(&user, &request, input.outcome, input.note, clock.wall_ms()).await?;
    let done = match input.outcome {
        Outcome::Approve => "Void approved.",
        Outcome::Reject => "Void rejected.",
    };
    inertia::flash("success", done)?;
    Ok(Redirect::back())
}
