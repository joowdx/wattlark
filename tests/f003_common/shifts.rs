//! Two days of attendants' shifts on a manual clock, worked from the shop's phone, for the owner's
//! shift and item screens (003 US4).

use std::sync::Arc;

use app::models::{Event, EventKind, Sale, Shift};
use app::services::Clock;
use app::support::fake::ManualClock;
use app::support::shop_time;
use laravel::model::create;
use laravel::testing::prelude::*;

use super::voids::{decide, latest_request};
use super::{Pos, open_shift, phone, pos, sell};

pub struct Days {
    pub p: Pos,
    pub clock: ManualClock,
    /// Ana's, 1 December 09:00–17:00: cash 2 × Wash, GCash 1 × Detergent, counted 620.00.
    pub anas: Shift,
    /// Ben's, from 2 December 09:00 and still open at 12:00: cash 1 × Wash, and 1 × Dry voided.
    pub bens: Shift,
    pub voided: Sale,
}

/// `text` (`YYYY-MM-DDTHH:MM`) in the shop's zone, in epoch ms.
pub fn at(p: &Pos, text: &str) -> i64 {
    shop_time::local_ms(text, &p.shop.time_zone).expect("a local time")
}

/// Moves `clock` to `text` in the shop's zone.
pub fn set(p: &Pos, clock: &ManualClock, text: &str) {
    clock.advance(at(p, text) - clock.wall_ms());
}

pub async fn two_days(app: &Application) -> Days {
    let p = pos().await;
    let clock = ManualClock::new(at(&p, "2026-12-01T09:00"));
    app.swap_as(Arc::new(clock.clone()) as Arc<dyn Clock>);

    let anas = open_shift(app, &p.ana, &p).await;
    let washes = [p.line(&p.wash, 2).await];
    sell(app, &p.ana, &p, &anas, None, &washes).await;
    // A minute apart, so the sales keep their order.
    set(&p, &clock, "2026-12-01T09:01");
    let detergent = [p.line(&p.detergent, 1).await];
    sell(app, &p.ana, &p, &anas, Some("GC20261201"), &detergent).await;
    set(&p, &clock, "2026-12-01T17:00");
    phone::close(&p.ana, &anas, 62_000).await.unwrap();

    set(&p, &clock, "2026-12-02T09:00");
    let bens = open_shift(app, &p.ben, &p).await;
    let wash = [p.line(&p.wash, 1).await];
    sell(app, &p.ben, &p, &bens, None, &wash).await;
    set(&p, &clock, "2026-12-02T09:01");
    let dry = [p.line(&p.dry, 1).await];
    let voided = sell(app, &p.ben, &p, &bens, None, &dry).await;
    phone::request_void(&p.ben, &voided, "rang up twice")
        .await
        .unwrap();
    decide(app, &p, &latest_request(&voided).await, "approve", "").await;
    let jumped = at(&p, "2026-12-02T10:00");
    create!(Event {
        shop_id: p.shop.id,
        device_id: None,
        machine_id: None,
        kind: EventKind::ClockAdjusted,
        cause: None,
        started_ms: jumped,
        ended_ms: Some(jumped),
        detail: "wall clock moved by +120 s",
        actor_user_id: None,
    })
    .await
    .unwrap();
    set(&p, &clock, "2026-12-02T12:00");
    Days {
        anas: Shift::find(anas.id).await.unwrap().unwrap(),
        bens,
        voided,
        clock,
        p,
    }
}
