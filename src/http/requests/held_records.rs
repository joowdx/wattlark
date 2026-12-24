//! The owner's answer to a held record (013 contracts/owner-web.md; data-model.md
//! `held_decisions.outcome`, `held_decisions.reason`).

use crate::models::{HeldOutcome, HeldRecordPolicy};

#[laravel::input]
#[validate(authorize(HeldRecordPolicy::decide, route("phone_record")))]
pub struct StoreHeldDecision {
    #[validate(required)]
    pub outcome: HeldOutcome,
    #[validate(
        required.message("Say why."),
        regex(r"\S").message("Say why."),
        max_length(200).message("Keep the reason to 200 characters.")
    )]
    pub reason: String,
    /// The same answer for what belongs to it.
    #[serde(default)]
    pub with_waiting: bool,
    /// Accept it also with the other problem the owner was told of.
    #[serde(default)]
    pub anyway: bool,
}
