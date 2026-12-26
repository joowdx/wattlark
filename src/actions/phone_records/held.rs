//! Why a record that waited is held for the owner instead of stored (013 research R4).

use laravel::db;
use laravel::model::create;
use laravel::validation::InvalidInput;

use super::{Marks, Reference, Work, known};
use crate::actions::{Made, Refusal};
use crate::models::{
    AuditAction, AuditEntity, AuditEntry, HeldName, HeldReason, Phone, PhoneRecord, RecordOutcome,
    User,
};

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
    let disabled = match last {
        Some(action) => action == AuditAction::Disable,
        None => AuditEntry::disabled_before_rebuild(user.id)
            .await?
            .is_some_and(|ms| ms < made.ms),
    };
    Ok(disabled.then_some(HeldReason::MadeAfterDisable))
}

/// The keys of the tablet's records that made what this one names.
pub(super) fn named_keys(work: &Work) -> Vec<String> {
    let named = match work {
        Work::ShiftClose { shift: named, .. }
        | Work::Sale { shift: named, .. }
        | Work::VoidRequest { sale: named, .. }
        | Work::PaymentUndo { payment: named, .. }
        | Work::Photos { order: named, .. } => vec![named],
        Work::Payment {
            order,
            shift,
            sales,
            ..
        } => [order, shift].into_iter().chain(sales).collect(),
        Work::Addition { order, shift, .. } => vec![order, shift],
        Work::Queue(new) => match &new.marks {
            Marks::Undo { undoes, .. } => vec![&new.order, undoes],
            _ => vec![&new.order],
        },
        Work::ShiftOpen { .. } | Work::Stock(_) => Vec::new(),
    };
    let keys = named.into_iter().filter_map(|named| match named {
        Reference::Key(key) => Some(key.clone()),
        Reference::Id(_) => None,
    });
    keys.collect()
}

/// The first of the records `named` that is held.
pub(super) async fn parent(phone: &Phone, named: &[String]) -> laravel::Result<Option<String>> {
    for key in named {
        let row = known(phone.id, key).await?;
        if let Some(row) = row.filter(|r| r.outcome == RecordOutcome::Held) {
            return Ok(Some(row.record_key));
        }
    }
    Ok(None)
}

/// Keeps the customer's `name` of the held `record` until the owner decides (014 research R9).
pub(super) async fn keep_name(record: &PhoneRecord, name: &str) -> laravel::Result<()> {
    create!(HeldName {
        record_id: record.id,
        shop_id: record.shop_id,
        name: name.to_owned(),
    })
    .await?;
    Ok(())
}

/// `work` with the name kept for its `record`, which is deleted here.
pub(super) async fn with_name(
    record: &PhoneRecord,
    mut work: Option<Work>,
) -> laravel::Result<Option<Work>> {
    let Some(held) = HeldName::find(record.id).await? else {
        return Ok(work);
    };
    if let Some(work) = &mut work {
        work.give_name(Some(held.name.clone()));
    }
    held.delete().await?;
    Ok(work)
}

/// Why the record that failed with `error` is held; the error itself when the server is at fault
/// and the record can be stored later.
pub(super) fn why(error: laravel::Error) -> laravel::Result<HeldReason> {
    if !refused_by_rule(&error) && !refused_by_database(&error) {
        return Err(error);
    }
    Ok(match error.downcast_ref::<Refusal>().map(|r| r.code) {
        Some("reference_used") => HeldReason::ReferenceUsed,
        Some("unknown_price") => HeldReason::UnknownPrice,
        Some("unknown_parts") => HeldReason::UnknownParts,
        Some("shift_already_closed") => HeldReason::ShiftAlreadyClosed,
        Some("void_live") => HeldReason::VoidLive,
        Some("not_paid") => HeldReason::NotPaid,
        _ => HeldReason::CannotStore,
    })
}

pub(super) fn refused_by_rule(error: &laravel::Error) -> bool {
    error.downcast_ref::<Refusal>().is_some()
        || error.downcast_ref::<InvalidInput>().is_some()
        || error.status().is_client_error()
}

/// A constraint or a trigger refused it, and would again however often it is sent.
pub(super) fn refused_by_database(error: &laravel::Error) -> bool {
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
