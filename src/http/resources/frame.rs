//! What the side list and the bottom bar show on every owner page (011 routes.md `frame`): the
//! shop's machines with their status, and its open shift with the cash it should hold.

use std::collections::HashMap;

use laravel::str::Uuid;
use serde::Serialize;

use super::MoneyResource;
use crate::actions::machine_statuses::{MachineStatus, StoredCycles};
use crate::actions::meter_states;
use crate::models::{MachineKind, Shift, Shop};
use crate::services::ChannelLive;
use crate::support::money::Money;

#[derive(Debug, Serialize)]
pub struct Frame {
    /// The server's clock when this was built; the screens count on from it.
    pub server_now_ms: i64,
    pub machines: Vec<FrameMachine>,
    pub open_shift: Option<FrameShift>,
}

#[derive(Debug, Serialize)]
pub struct FrameMachine {
    pub id: Uuid,
    pub name: String,
    pub kind: MachineKind,
    /// Where the live feed tells of it.
    pub channel_id: Option<Uuid>,
    /// `None` without a meter.
    pub status: Option<MachineStatus>,
}

#[derive(Debug, Serialize)]
pub struct FrameShift {
    pub id: Uuid,
    pub attendant: String,
    pub opened_ms: i64,
    pub expected: MoneyResource,
}

impl Frame {
    pub async fn load(
        shop: &Shop,
        live: &HashMap<Uuid, ChannelLive>,
        now_ms: i64,
    ) -> laravel::Result<Self> {
        let cycles = StoredCycles::of(shop.id).await?;
        let (fitted, _) = meter_states::fitted(shop, live, now_ms).await?;
        let machines = fitted
            .into_iter()
            .map(|(machine, on)| FrameMachine {
                id: machine.id,
                kind: machine.kind,
                channel_id: on.as_ref().map(|on| on.channel.id),
                status: on
                    .map(|on| cycles.status(&machine, on.meter.account_id, &on.state, now_ms)),
                name: machine.name,
            })
            .collect();
        let open_shift = match Shift::open_in(shop.id).await? {
            Some(shift) => Some(FrameShift::new(shop, shift).await?),
            None => None,
        };
        Ok(Self {
            server_now_ms: now_ms,
            machines,
            open_shift,
        })
    }
}

impl FrameShift {
    async fn new(shop: &Shop, shift: Shift) -> laravel::Result<Self> {
        let attendant = shift.attendant().await?;
        let (id, opened_ms) = (shift.id, shift.opened_ms);
        let mut totals = Shift::totals(&[shift]).await?;
        let expected = totals.remove(&id).unwrap_or_default().expected_minor;
        Ok(Self {
            id,
            attendant,
            opened_ms,
            expected: MoneyResource::new(Money(expected), &shop.currency),
        })
    }
}
