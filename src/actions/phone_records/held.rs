//! Why a record that waited is held for the owner instead of stored (013 research R4).

use laravel::db;
use laravel::validation::InvalidInput;

use super::{Reference, Work, known};
use crate::actions::{Made, Refusal};
use crate::models::{AuditAction, AuditEntity, AuditEntry, HeldReason, Phone, RecordOutcome, User};

pub(super) struct Held {
    pub reason: HeldReason,
    /// The key of the held record it belongs to.
    pub waits_for: Option<String>,
}

impl From<HeldReason> for Held {
    fn from(reason: HeldReason) -> Self {
        Self {
            reason,
            waits_for: None,
        }
    }
}

/// The owner's change that a record made after it needs their word for (AS6-4).
pub(super) async fn owners_change(
    phone: &Phone,
    user: &User,
    made: &Made,
) -> laravel::Result<Option<HeldReason>> {
    if phone.revoked_ms.is_some_and(|ms| ms < made.ms) {
        return Ok(Some(HeldReason::MadeAfterRevoke));
    }
    let actions = [AuditAction::Enable, AuditAction::Disable];
    let last = AuditEntry::last_before(AuditEntity::User, user.id, &actions, made.ms).await?;
    Ok((last == Some(AuditAction::Disable)).then_some(HeldReason::MadeAfterDisable))
}

/// The key of the tablet's record that made the shift or sale this one names.
pub(super) fn named_key(work: &Work) -> Option<String> {
    match work {
        Work::ShiftClose { shift: named, .. }
        | Work::Sale { shift: named, .. }
        | Work::VoidRequest { sale: named, .. } => match named {
            Reference::Key(key) => Some(key.clone()),
            Reference::Id(_) => None,
        },
        Work::ShiftOpen { .. } | Work::Stock(_) => None,
    }
}

/// Why the record that failed with `error` is held; the error itself when the server is at fault
/// and the record can be stored later.
pub(super) async fn why(
    phone: &Phone,
    named: Option<String>,
    error: laravel::Error,
) -> laravel::Result<Held> {
    if !refused_by_rule(&error) && !refused_by_database(&error) {
        return Err(error);
    }
    let reason = match error.downcast_ref::<Refusal>().map(|r| r.code) {
        Some("gcash_ref_used") => HeldReason::GcashRefUsed,
        Some("unknown_price") => HeldReason::UnknownPrice,
        Some("shift_already_closed") => HeldReason::ShiftAlreadyClosed,
        Some("void_live") => HeldReason::VoidLive,
        _ => HeldReason::CannotStore,
    };
    if reason == HeldReason::CannotStore
        && let Some(key) = named
        && let Some(row) = known(phone.id, &key).await?
        && row.outcome == RecordOutcome::Held
    {
        return Ok(Held {
            reason: HeldReason::WaitsForHeld,
            waits_for: Some(key),
        });
    }
    Ok(reason.into())
}

pub(super) fn refused_by_rule(error: &laravel::Error) -> bool {
    error.downcast_ref::<Refusal>().is_some()
        || error.downcast_ref::<InvalidInput>().is_some()
        || error.status().is_client_error()
}

/// A constraint or a trigger refused it, and would again however often it is sent.
fn refused_by_database(error: &laravel::Error) -> bool {
    const SQLITE_TRIGGER: &str = "1811";
    const POSTGRES_RAISED: &str = "P0001";
    db::is_unique_violation(error)
        || db::is_check_violation(error)
        || db::is_foreign_key_violation(error)
        || matches!(
            error.downcast_ref::<db::sqlx::Error>(),
            Some(db::sqlx::Error::Database(e))
                if matches!(e.code().as_deref(), Some(SQLITE_TRIGGER | POSTGRES_RAISED))
        )
}
