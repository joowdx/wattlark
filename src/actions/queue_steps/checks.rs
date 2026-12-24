//! What a step needs before it is stored, and the refusals.

use laravel::http::StatusCode;
use laravel::str::Uuid;

use super::{Into, Marking};
use crate::actions::Refusal;
use crate::actions::queue_entries::Details;
use crate::models::{Machine, MachineKind};
use crate::services::order_replay::{OrderNow, Stage};

impl Marking<'_> {
    /// Clothes that are not ready are given back only with a reason; those not paid only by the
    /// owner, with a reason, and the order stays owed.
    pub(super) fn released(&self, reason: &Option<String>) -> laravel::Result<Details> {
        let owed = self.order.owed_minor.is_some();
        if owed && !self.by_owner {
            let message = "This order is not paid.";
            return Err(Refusal::error(
                StatusCode::CONFLICT,
                "not_paid",
                None,
                message,
            ));
        }
        let ready = self.now.stage >= Stage::Ready;
        let missing = match (ready, owed) {
            (false, _) => Some("This order is not ready. Say why it is released now."),
            (_, true) => Some("This order is not paid. Say why it is released now."),
            _ => None,
        };
        if let Some(message) = missing.filter(|_| reason.is_none()) {
            return Err(Refusal::error(
                StatusCode::UNPROCESSABLE_ENTITY,
                "reason_needed",
                Some("reason"),
                message,
            ));
        }
        Ok(Details {
            reason: reason.clone(),
            ..Details::default()
        })
    }

    pub(super) fn undone(&self, undoes: Uuid, reason: &Option<String>) -> laravel::Result<Details> {
        if self.now.stage == Stage::Released && reason.is_none() {
            return Err(Refusal::invalid("reason", "Say why it is not released."));
        }
        Ok(Details {
            undoes: Some(undoes),
            reason: reason.clone(),
            ..Details::default()
        })
    }
}

/// The active machine of the shop that takes the run.
pub(super) async fn usable(shop: Uuid, into: &Into) -> laravel::Result<Machine> {
    let refused = |message: String| Refusal::invalid("machine_id", message);
    let machine = Machine::query()
        .filter(Machine::id.eq(into.machine))
        .filter(Machine::shop_id.eq(shop))
        .first()
        .await?
        .ok_or_else(|| refused("Pick a machine of this shop.".to_owned()))?;
    if machine.kind != into.run.kind {
        let kind = match into.run.kind {
            MachineKind::Washer => "washer",
            MachineKind::Dryer => "dryer",
        };
        return Err(refused(format!("Pick a {kind}.")));
    }
    if !machine.active {
        return Err(refused(format!("{} is not used any more.", machine.name)));
    }
    Ok(machine)
}

/// Somebody else marked a step on it since the device last read the queue.
pub(super) fn moved_on(now: &OrderNow) -> laravel::Error {
    let (code, message) = match now.stage {
        Stage::Released => ("already_released", "This order was already released."),
        _ => ("order_changed", "This order was just changed."),
    };
    Refusal::error(StatusCode::CONFLICT, code, None, message)
}

pub(super) fn does_not_fit() -> laravel::Error {
    Refusal::error(
        StatusCode::UNPROCESSABLE_ENTITY,
        "step_not_possible",
        None,
        "This step does not fit the order any more.",
    )
}
