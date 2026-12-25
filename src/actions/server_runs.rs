//! The server witnessing itself (001 research R7): a run per start, `server_stopped` gaps for
//! the time it was down and `clock_adjusted` events when the wall clock jumps.

use laravel::model::create;
use laravel::str::Uuid;

use crate::models::{Event, EventKind, Fitting, GapCause, Meter, Reading, ServerRun, Shop};
use crate::services::recorder::STOPPED_MIN_MS;
use crate::support::transaction;

/// A wall-clock change larger than this (either way) is recorded as `clock_adjusted`.
pub const CLOCK_JUMP_MS: i64 = 60_000;

/// Closes the events a stopped server left open at its last heartbeat, gives every enabled meter
/// a `server_stopped` gap when the stop lasted [`STOPPED_MIN_MS`] or more, and starts a new run.
pub async fn start(now: i64) -> laravel::Result<ServerRun> {
    transaction::write(async || {
        if let Some(beat) = ServerRun::last_heartbeat().await? {
            let in_gap = Event::close_all_open(beat, "closed when the server stopped").await?;
            if now - beat >= STOPPED_MIN_MS {
                stopped_gaps(beat, now, &in_gap).await?;
            }
        }
        ServerRun::start(now).await
    })
    .await
}

async fn stopped_gaps(beat: i64, now: i64, in_gap: &[Uuid]) -> laravel::Result<()> {
    let meters = Meter::query()
        .filter(Meter::enabled.eq(true))
        .order_by(Meter::created_ms)
        .order_by(Meter::mac)
        .get()
        .await?;
    for meter in meters {
        let machine = Fitting::query()
            .filter(Fitting::device_id.eq(meter.id))
            .filter(Fitting::to_ms.is_null())
            .first()
            .await?
            .map(|a| a.machine_id);
        // A meter already in a gap was last witnessed when that gap was closed (the heartbeat).
        let last = Reading::latest(meter.id).await?.map(|r| r.ts_ms);
        let started = if in_gap.contains(&meter.id) {
            beat
        } else {
            last.unwrap_or(beat)
        };
        create!(Event {
            shop_id: meter.shop_id,
            meter_id: Some(meter.id),
            machine_id: machine,
            kind: EventKind::Gap,
            cause: Some(GapCause::ServerStopped),
            started_ms: started.min(now),
            ended_ms: Some(now),
            detail: format!(
                "server was not running for {} s",
                (now - beat).max(0) / 1000
            ),
            actor_user_id: None,
        })
        .await?;
    }
    Ok(())
}

/// Writes `run`'s heartbeat and, after a wall-clock jump, a `clock_adjusted` event for every shop.
pub async fn beat(run: Uuid, wall: i64, jump: i64) -> laravel::Result<()> {
    let jumped = jump.abs() > CLOCK_JUMP_MS;
    if jumped {
        tracing::warn!(jump_ms = jump, "wall clock changed");
    }
    transaction::write(async || {
        ServerRun::beat(run, wall).await?;
        if !jumped {
            return Ok(());
        }
        for shop in Shop::query()
            .order_by(Shop::created_ms)
            .order_by(Shop::name)
            .get()
            .await?
        {
            create!(Event {
                shop_id: shop.id,
                meter_id: None,
                machine_id: None,
                kind: EventKind::ClockAdjusted,
                cause: None,
                started_ms: wall,
                ended_ms: Some(wall),
                detail: format!("wall clock moved by {:+} s", jump / 1000),
                actor_user_id: None,
            })
            .await?;
        }
        Ok(())
    })
    .await
}
