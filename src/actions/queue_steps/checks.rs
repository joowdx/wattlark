//! What a step needs before it is stored, and the refusals.

use laravel::http::StatusCode;
use laravel::str::Uuid;

use super::{Into, Marking, NamedThing};
use crate::actions::Refusal;
use crate::actions::queue_entries::Details;
use crate::models::{HeldReason, Machine, MachineKind};
use crate::services::order_replay::{OrderNow, Stage};

/// The reason kept for clothes given back before they were ready, when nobody could be asked.
const RELEASED_OFFLINE: &str = "Released while offline";

impl Marking<'_> {
    /// What is not ready is given back only with a reason; an order not paid only by the owner, with a
    /// reason, and it stays owed. A release that waited cannot ask any more.
    pub(super) fn released(
        &self,
        reason: &Option<String>,
        named: Option<&[NamedThing]>,
    ) -> laravel::Result<Details> {
        let made = self.by.made;
        let given = self.given(named)?;
        let is_ready = |now: &OrderNow| given.things.iter().all(|thing| now.is_ready(thing));
        let ready = !given.here
            || if made.waited() {
                is_ready(&self.order.as_of(made.ms, &self.added))
            } else {
                is_ready(&self.now)
            };
        let owed = self.order.owed_minor.is_some() && given.here;
        let accepted = made
            .accepted()
            .filter(|_| owed && made.accepted_despite(HeldReason::NotPaid));
        if owed && !self.by_owner && accepted.is_none() {
            let message = "This order is not paid.";
            return Err(Refusal::error(
                StatusCode::CONFLICT,
                "not_paid",
                None,
                message,
            ));
        }
        let missing = match (ready, owed) {
            (false, _) => Some("This order is not ready. Say why it is released now."),
            (_, true) => Some("This order is not paid. Say why it is released now."),
            _ => None,
        };
        let reason = match (accepted, missing) {
            (Some(owner), _) => Some(owner.reason.clone()),
            (None, Some(message)) if reason.is_none() => {
                if !made.waited() {
                    return Err(Refusal::error(
                        StatusCode::UNPROCESSABLE_ENTITY,
                        "reason_needed",
                        Some("reason"),
                        message,
                    ));
                }
                Some(RELEASED_OFFLINE.to_owned())
            }
            _ => reason.clone(),
        };
        Ok(Details {
            reason,
            leaves_some: given.leaves_some,
            things: given.things,
            ..Details::default()
        })
    }

    pub(super) fn undone(
        &self,
        undoes: Uuid,
        reason: &Option<String>,
        named: Option<&[NamedThing]>,
    ) -> laravel::Result<Details> {
        self.order.entry(undoes).ok_or_else(does_not_fit)?;
        let release = self.now.releases.iter().any(|r| r.entry == undoes);
        let released = release || self.now.stage == Stage::Released;
        if released && reason.is_none() && !self.waited() {
            return Err(Refusal::invalid("reason", "Say why it is not released."));
        }
        let things = named.map(|named| self.taken_back(undoes, named));
        Ok(Details {
            undoes: Some(undoes),
            reason: reason.clone(),
            things: things.transpose()?.unwrap_or_default(),
            ..Details::default()
        })
    }
}

/// The machine of the shop that takes the run; a retired one only when the step `waited`.
pub(super) async fn usable(shop: Uuid, into: &Into, waited: bool) -> laravel::Result<Machine> {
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
    if !machine.active && !waited {
        return Err(refused(format!("{} is not used any more.", machine.name)));
    }
    Ok(machine)
}

/// Somebody else marked a step on it since the device last read the queue.
pub(super) fn moved_on(now: &OrderNow) -> laravel::Error {
    match now.stage {
        Stage::Released => already_released(),
        _ => changed(),
    }
}

pub(super) fn already_released() -> laravel::Error {
    let message = "This order was already released.";
    Refusal::error(StatusCode::CONFLICT, "already_released", None, message)
}

pub(super) fn changed() -> laravel::Error {
    let message = "This order was just changed.";
    Refusal::error(StatusCode::CONFLICT, "order_changed", None, message)
}

pub(super) fn does_not_fit() -> laravel::Error {
    Refusal::error(
        StatusCode::UNPROCESSABLE_ENTITY,
        "step_not_possible",
        None,
        "This step does not fit the order any more.",
    )
}
