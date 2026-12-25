//! Enabling and disabling a meter (001 FR-012). Disabling stops its poller before anything is
//! written, so no reading lands after the `meter_disabled` event.

use laravel::model::{create, update};
use laravel::str::Uuid;
use serde_json::json;

use crate::models::{
    AuditAction, AuditEntity, AuditEntry, Event, EventKind, Fitting, Meter, MeterChannel,
    NewAuditEntry,
};
use crate::services::cycles::journal;
use crate::services::recorder::Recorder;
use crate::services::{ChannelLive, PollState};
use crate::support::transaction;

pub async fn enable(
    actor: Uuid,
    meter: Meter,
    recorder: &Recorder,
    now_ms: i64,
) -> laravel::Result<Meter> {
    set(actor, meter, true, recorder, now_ms).await
}

pub async fn disable(
    actor: Uuid,
    meter: Meter,
    recorder: &Recorder,
    now_ms: i64,
) -> laravel::Result<Meter> {
    set(actor, meter, false, recorder, now_ms).await
}

async fn set(
    actor: Uuid,
    meter: Meter,
    enabled: bool,
    recorder: &Recorder,
    now_ms: i64,
) -> laravel::Result<Meter> {
    if meter.enabled == enabled {
        return Ok(meter);
    }
    if !enabled {
        recorder.stop(meter.id).await;
    }
    let written = write(actor, &meter, enabled, now_ms).await;
    recorder.reload(meter.id).await?;
    let (meter, fitted) = written?;
    if !enabled {
        let live = recorder.live();
        for on in &fitted {
            match journal::metering_stopped(on.machine_id, on.channel_id, now_ms).await {
                Ok(starts) => {
                    for s in starts {
                        live.cycle(on.channel_id, on.machine_id, s).await;
                    }
                }
                Err(e) => {
                    tracing::warn!(meter = %meter.id, error = %e, "cannot end the open cycle")
                }
            }
        }
        for channel in MeterChannel::of(meter.id).await? {
            let on = fitted.iter().find(|on| on.channel_id == channel.id);
            let disabled = ChannelLive {
                meter: meter.id,
                shop: meter.shop_id,
                account: meter.account_id,
                machine: on.map(|on| on.machine_id),
                state: PollState::Disabled,
                gap_cause: None,
                since_ms: now_ms,
                ip: meter.last_ip.clone(),
                last_reading: None,
                tick_mono: i64::MIN,
                status: None,
            };
            live.announce(channel.id, disabled);
        }
    }
    Ok(meter)
}

async fn write(
    actor: Uuid,
    meter: &Meter,
    enabled: bool,
    now_ms: i64,
) -> laravel::Result<(Meter, Vec<Fitting>)> {
    transaction::write(async || {
        update!(Meter::query().filter(Meter::id.eq(meter.id)) { enabled }).await?;
        let fitted = Fitting::open_for_meter(meter.id).await?;
        let (kind, action, detail) = if enabled {
            (
                EventKind::MeterEnabled,
                AuditAction::Enable,
                "enabled by the owner",
            )
        } else {
            let closed = Event::close_open_for_meter(meter.id, now_ms, "meter disabled").await?;
            let detail = if closed > 0 {
                "disabled by the owner; open events closed"
            } else {
                "disabled by the owner"
            };
            (EventKind::MeterDisabled, AuditAction::Disable, detail)
        };
        create!(Event {
            shop_id: meter.shop_id,
            meter_id: Some(meter.id),
            channel_id: None,
            machine_id: Fitting::only_machine(&fitted),
            kind,
            cause: None,
            started_ms: now_ms,
            ended_ms: Some(now_ms),
            detail: detail.to_owned(),
            actor_user_id: Some(actor),
        })
        .await?;
        AuditEntry::append(NewAuditEntry {
            actor: Some(actor),
            shop: Some(meter.shop_id),
            entity: AuditEntity::Meter,
            entity_id: meter.id,
            action,
            data: json!({ "enabled": enabled }),
        })
        .await?;
        let meter = Meter::find(meter.id)
            .await?
            .expect("updated in this transaction");
        Ok((meter, fitted))
    })
    .await
}
