//! Reads the recorder tests assert on.
use laravel::str::Uuid;

use app::actions::Refusal;
use app::models::{Event, EventKind, MeterChannel};
use laravel::db;

/// The refusal's status and code.
pub fn refused<T: std::fmt::Debug>(r: laravel::Result<T>) -> (u16, &'static str) {
    let e = r.expect_err("refused");
    let code = e.downcast_ref::<Refusal>().expect("a refusal").code;
    (e.status().as_u16(), code)
}

/// Every event of a meter, oldest first.
pub async fn events_for(device: Uuid) -> Vec<Event> {
    Event::query()
        .filter(Event::meter_id.eq(device))
        .order_by(Event::id)
        .get()
        .await
        .unwrap()
}

/// Events of one kind for a shop, oldest first.
pub async fn shop_events(shop: Uuid, kind: EventKind) -> Vec<Event> {
    Event::query()
        .filter(Event::shop_id.eq(shop))
        .filter(Event::kind.eq(kind))
        .order_by(Event::id)
        .get()
        .await
        .unwrap()
}

pub fn gaps(ev: &[Event]) -> Vec<&Event> {
    of_kind(ev, EventKind::Gap)
}

pub fn of_kind(ev: &[Event], kind: EventKind) -> Vec<&Event> {
    ev.iter().filter(|e| e.kind == kind).collect()
}

/// A count or other integer from SQL the test writes (`-1` for NULL).
pub async fn scalar(sql: &str) -> i64 {
    db::default_connection()
        .unwrap()
        .query(db::sqlx::AssertSqlSafe(format!(
            "SELECT coalesce(({sql}), -1)"
        )))
        .scalar::<i64>()
        .await
        .unwrap_or_else(|e| panic!("{sql}: {e}"))
        .unwrap()
}

pub async fn count(table: &str) -> i64 {
    scalar(&format!("SELECT count(*) FROM {table}")).await
}

/// The first channel of a meter.
pub async fn channel(meter: Uuid) -> Uuid {
    MeterChannel::of(meter).await.unwrap()[0].id
}

/// The channels of a meter, for SQL.
fn channels_of(meter: Uuid) -> String {
    format!("SELECT id FROM meter_channels WHERE meter_id = '{meter}'")
}

/// Newest reading time of a meter.
pub async fn last_reading_ms(device: Uuid) -> i64 {
    scalar(&format!(
        "SELECT max(ts_ms) FROM readings WHERE channel_id IN ({})",
        channels_of(device)
    ))
    .await
}

/// First reading time of a meter at or after `ms`.
pub async fn first_reading_from(device: Uuid, ms: i64) -> i64 {
    scalar(&format!(
        "SELECT min(ts_ms) FROM readings WHERE channel_id IN ({}) AND ts_ms >= {ms}",
        channels_of(device)
    ))
    .await
}

pub async fn readings_since(device: Uuid, ms: i64) -> i64 {
    scalar(&format!(
        "SELECT count(*) FROM readings WHERE channel_id IN ({}) AND ts_ms > {ms}",
        channels_of(device)
    ))
    .await
}

/// `account/status_change` entries the server wrote for an account.
pub async fn status_changes(account: Uuid) -> i64 {
    scalar(&format!(
        "SELECT count(*) FROM audit_log WHERE entity = 'account' AND action = 'status_change'
         AND entity_id = '{account}' AND actor_user_id IS NULL"
    ))
    .await
}
