//! Enabling and disabling a plug (001 FR-012). Disabling stops its poller before anything is
//! written, so no reading lands after the `device_disabled` event.

use laravel::model::{create, update};
use laravel::str::Uuid;
use serde_json::json;

use crate::models::{
    Assignment, AuditAction, AuditEntity, AuditEntry, Event, EventKind, NewAuditEntry, Plug,
};
use crate::services::cycles::journal;
use crate::services::recorder::Recorder;
use crate::services::{PlugLive, PollState};
use crate::support::transaction;

pub async fn enable(
    actor: Uuid,
    plug: Plug,
    recorder: &Recorder,
    now_ms: i64,
) -> laravel::Result<Plug> {
    set(actor, plug, true, recorder, now_ms).await
}

pub async fn disable(
    actor: Uuid,
    plug: Plug,
    recorder: &Recorder,
    now_ms: i64,
) -> laravel::Result<Plug> {
    set(actor, plug, false, recorder, now_ms).await
}

async fn set(
    actor: Uuid,
    plug: Plug,
    enabled: bool,
    recorder: &Recorder,
    now_ms: i64,
) -> laravel::Result<Plug> {
    if plug.enabled == enabled {
        return Ok(plug);
    }
    if !enabled {
        recorder.stop(plug.id).await;
    }
    let written = write(actor, &plug, enabled, now_ms).await;
    recorder.reload(plug.id).await?;
    let (plug, machine) = written?;
    if !enabled {
        if let Some(m) = machine {
            match journal::metering_stopped(m, plug.id, now_ms).await {
                Ok(starts) => {
                    for s in starts {
                        recorder.live().cycle(plug.id, m, s).await;
                    }
                }
                Err(e) => tracing::warn!(plug = %plug.id, error = %e, "cannot end the open cycle"),
            }
        }
        recorder.live().announce(
            plug.id,
            PlugLive {
                shop: plug.shop_id,
                account: Some(plug.account_id),
                machine,
                state: PollState::Disabled,
                gap_cause: None,
                since_ms: now_ms,
                ip: plug.last_ip.clone(),
                last_reading: None,
                tick_mono: i64::MIN,
                status: None,
            },
        );
    }
    Ok(plug)
}

async fn write(
    actor: Uuid,
    plug: &Plug,
    enabled: bool,
    now_ms: i64,
) -> laravel::Result<(Plug, Option<Uuid>)> {
    transaction::write(async || {
        update!(Plug::query().filter(Plug::id.eq(plug.id)) { enabled }).await?;
        let machine = Assignment::open_for_plug(plug.id)
            .await?
            .map(|a| a.machine_id);
        let (kind, action, detail) = if enabled {
            (
                EventKind::DeviceEnabled,
                AuditAction::Enable,
                "enabled by the owner",
            )
        } else {
            let closed = Event::close_open_for_plug(plug.id, now_ms, "device disabled").await?;
            let detail = if closed > 0 {
                "disabled by the owner; open events closed"
            } else {
                "disabled by the owner"
            };
            (EventKind::DeviceDisabled, AuditAction::Disable, detail)
        };
        create!(Event {
            shop_id: plug.shop_id,
            device_id: Some(plug.id),
            machine_id: machine,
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
            shop: Some(plug.shop_id),
            entity: AuditEntity::Device,
            entity_id: plug.id,
            action,
            data: json!({ "enabled": enabled }),
        })
        .await?;
        let plug = Plug::find(plug.id)
            .await?
            .expect("updated in this transaction");
        Ok((plug, machine))
    })
    .await
}
