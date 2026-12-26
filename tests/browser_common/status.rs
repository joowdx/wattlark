//! The status page in a real browser: open it signed in, read a card, unplug its meter.

use std::time::Duration;

use app::models::{Cycle, CycleClosing, Machine, Witness};
use app::services::DriverError;
use app::support::fake::Behaviour;
use laravel::Application;
use laravel::str::Uuid;

use super::*;

pub const GAP_WITHIN: Duration = Duration::from_secs(THRESHOLD_S + 3);

/// The machine on the page: its card, or its place in a row of what needs a look.
pub fn card(f: &Fixture) -> String {
    format!("document.getElementById('meter-{}')", f.device)
}

/// The row of what needs a look that the machine is in, with the cause and what to do.
fn problem(f: &Fixture) -> String {
    format!(
        "document.querySelector('section[aria-labelledby=look-heading] > ul > li:has(#meter-{})')",
        f.device
    )
}

/// Opens the status page signed in, and waits for the meter's first reading on it.
pub async fn open_status(chrome: &Chrome, server: &Server, f: &Fixture) -> Tab {
    let tab = chrome.tab(server, PHONE).await;
    tab.sign_in(&format!("/shops/{}/status", f.shop)).await;
    let c = card(f);
    let reading = format!("{c}?.dataset.state === 'recording' && /\\d W/.test({c}.textContent)");
    tab.must(reading, "no reading on the status page").await;
    tab.js("window.__same_page = 1").await;
    tab
}

pub async fn text(tab: &Tab, f: &Fixture) -> String {
    let t = tab.js(format!("{}.textContent", card(f))).await;
    t.as_str().unwrap_or_default().to_owned()
}

/// Unplugs the meter and checks its row shows the gap with its cause within threshold + 3 s.
pub async fn unplugged_shows_the_gap(app: Application, test: &str) {
    let Some(chrome) = chrome(test).await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let _clock = pump(&t.clock);
    let server = serve(&app).await;
    let tab = open_status(&chrome, &server, &f).await;

    f.meter
        .set(|p| p.behaviour = Behaviour::Fail(DriverError::Unreachable("unplugged".into())));
    let gap = format!(
        "{}?.querySelector('[data-status]')?.textContent === 'Offline'",
        problem(&f)
    );
    let took = tab.wait_for(&gap, GAP_WITHIN).await;
    assert!(
        took.is_some(),
        "no gap on screen within threshold + 3 s: {}",
        text(&tab, &f).await
    );
    let now = tab.js(format!("{}.textContent", problem(&f))).await;
    let now = now.as_str().unwrap_or_default();
    for part in ["Offline", "Meter not answering on the network", "since "] {
        assert!(now.contains(part), "{part:?} missing: {now}");
    }
    let hint = format!(
        "{}.querySelector('a[href$=\"/meters#add\"]') !== null",
        problem(&f)
    );
    assert_eq!(tab.js(hint).await, true, "no way to find it");
    assert_eq!(tab.js("window.__same_page").await, 1, "the page reloaded");
    chrome.close().await;
}

/// What the recorder does when its detector opens a cycle: store it, then tell the screens.
pub async fn start_run(t: &Api, (shop, machine, device): (Uuid, Uuid, Uuid), started_ms: i64) {
    let profile_id = Machine::find(machine).await.unwrap().unwrap().profile_id;
    let witness = Witness {
        shop_id: shop,
        machine_id: machine,
        channel_id: channel_at(device, 1).await,
        profile_id,
        profile_validated: true,
    };
    Cycle::open(witness, started_ms).await.unwrap();
    t.recorder
        .live()
        .cycle(channel_at(device, 1).await, machine, started_ms)
        .await;
}

/// Closes the run that `start_run` opened, as finished now.
pub async fn finish_run(t: &Api, f: &Fixture, started_ms: i64) {
    let closing = CycleClosing {
        ended_ms: t.now(),
        reason: None,
        energy_wh: 300.0,
        peak_w: 2000.0,
    };
    Cycle::close(f.machine, started_ms, closing).await.unwrap();
    t.recorder
        .live()
        .cycle(channel_at(f.device, 1).await, f.machine, started_ms)
        .await;
}

impl Fixture {
    /// The shop, machine and meter a run is seen on.
    pub fn run(&self) -> (Uuid, Uuid, Uuid) {
        (self.shop, self.machine, self.device)
    }
}

/// `count` machines of `shop`, each with its meter and in a cycle that began now.
pub async fn running_machines(t: &Api, shop: Uuid, count: usize) -> Vec<Uuid> {
    let mut machines = Vec::new();
    for (machine, meter) in washers(t, shop, count).await {
        start_run(t, (shop, machine, meter), t.now()).await;
        machines.push(machine);
    }
    machines
}

/// `count` machines of `shop`, each with its meter, all on one account.
pub async fn washers(t: &Api, shop: Uuid, count: usize) -> Vec<(Uuid, Uuid)> {
    let account = t.save_account(shop, TAPO_USERNAME, TAPO_PASSWORD).await;
    let mut washers = Vec::new();
    for i in 1..=count {
        let machine = t.create_machine(shop, &format!("Washer {i}")).await;
        let (ip, mac) = (
            format!("192.168.1.{}", 100 + i),
            format!("AA:BB:CC:DD:EF:{i:02X}"),
        );
        let meter = t.meter_in(shop, account, (&ip, &mac), Some(machine)).await;
        washers.push((machine, meter));
    }
    washers
}
