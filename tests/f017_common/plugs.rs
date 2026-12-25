//! Machines that really run: one with a cycle but no plug that records says nothing (009).
#![allow(dead_code)]

use app::models::{
    Assignment, Cycle, CycleClosing, GapCause, Machine, Plug, Reading, Shop, Witness,
};
use app::services::{LiveFeed, PlugLive, PollState};
use laravel::model::create;
use laravel::testing::prelude::*;

const HOUR: i64 = 3_600_000;

pub struct Plugged {
    pub machine: Machine,
    pub plug: Plug,
}

/// `machine` gets a plug that has recorded for an hour.
pub async fn plugged(app: &Application, shop: &Shop, machine: &Machine, now_ms: i64) -> Plugged {
    let plug = Plug::factory().recycle(shop).create().await.unwrap();
    create!(Assignment {
        shop_id: machine.shop_id,
        machine_id: machine.id,
        device_id: plug.id,
        from_ms: now_ms - 2 * HOUR,
    })
    .await
    .unwrap();
    let plugged = Plugged {
        machine: machine.clone(),
        plug,
    };
    plugged
        .is(app, PollState::Recording, None, now_ms - HOUR)
        .await;
    plugged
}

impl Plugged {
    /// What the plug's poller says since `since_ms`.
    pub async fn is(
        &self,
        app: &Application,
        state: PollState,
        gap_cause: Option<GapCause>,
        since_ms: i64,
    ) {
        let live = PlugLive {
            shop: self.machine.shop_id,
            account: Some(self.plug.account_id),
            machine: Some(self.machine.id),
            state,
            gap_cause,
            since_ms,
            ip: None,
            last_reading: Some(Reading {
                device_id: self.plug.id,
                ts_ms: since_ms,
                shop_id: self.machine.shop_id,
                machine_id: Some(self.machine.id),
                power_w: 300.0,
                voltage_v: Some(230.0),
                current_a: Some(1.4),
                relay_on: true,
            }),
            tick_mono: 0,
            status: None,
        };
        let changed = live.clone();
        let feed = app.resolve::<LiveFeed>().await;
        feed.update(self.plug.id, || live, |l| *l = changed);
    }

    /// Its plug cannot be reached any more, so nobody knows whether it runs.
    pub async fn goes_offline(&self, app: &Application, at_ms: i64) {
        let cause = Some(GapCause::PlugUnreachable);
        self.is(app, PollState::Gap, cause, at_ms).await;
    }

    /// A cycle starts; returns when, which is how it is named to end it.
    pub async fn starts(&self, at_ms: i64) -> i64 {
        let witness = Witness {
            shop_id: self.machine.shop_id,
            machine_id: self.machine.id,
            device_id: self.plug.id,
            profile_id: self.machine.profile_id,
            profile_validated: true,
        };
        Cycle::open(witness, at_ms).await.unwrap();
        at_ms
    }

    pub async fn ends(&self, started: i64, at_ms: i64) {
        let closing = CycleClosing {
            ended_ms: at_ms,
            reason: None,
            energy_wh: 100.0,
            peak_w: 300.0,
        };
        Cycle::close(self.machine.id, started, closing)
            .await
            .unwrap();
    }
}
