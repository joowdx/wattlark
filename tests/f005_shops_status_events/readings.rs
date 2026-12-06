//! A machine's readings page: by default its last hour, live when it records, else the last hour
//! it recorded; the list is newest first (008 FR-004).
use super::*;

fn path(f: &Fixture, machine: impl std::fmt::Display) -> String {
    format!("/shops/{}/machines/{machine}/readings", f.shop.id)
}

#[laravel::test]
async fn machine_readings_show_the_last_hour_up_to_now(app: Application) {
    let f = fixture(&app).await;
    for ts in [f.now - 3_700_000, f.now - 2_000, f.now - 1_000] {
        reading(&f, ts).record().await.unwrap();
    }

    let page = open(&app, &f.owner, &path(&f, f.machine.id)).await;
    page.component("MachineReadings")
        .equals("machine.id", f.machine.id)
        .equals("machine.name", "Washer 1")
        .equals("machine.device.id", f.plug.id)
        .equals("window.to_ms", f.now)
        .equals("window.from_ms", f.now - 3_600_000)
        .equals("window.live", true)
        .equals("threshold_ms", 10_000);
    let readings = page.prop("latest").unwrap().as_array().unwrap().clone();
    assert_eq!(
        readings
            .iter()
            .map(|r| r["ts_ms"].as_i64().unwrap())
            .collect::<Vec<_>>(),
        [f.now - 1_000, f.now - 2_000]
    );
    assert_eq!(
        readings[1],
        json!({ "ts_ms": f.now - 2_000, "power_w": 2.0, "voltage_v": 230.0, "current_a": 0.01, "relay_on": true })
    );
}

#[laravel::test]
async fn machine_readings_fall_back_to_the_last_hour_recorded(app: Application) {
    let f = fixture(&app).await;
    let last = f.now - 86_400_000;
    for ts in [last - 3_600_000, last - 60_000, last] {
        reading(&f, ts).record().await.unwrap();
    }

    let page = open(&app, &f.owner, &path(&f, f.machine.id)).await;
    page.equals("window.to_ms", last + 1)
        .equals("window.from_ms", last + 1 - 3_600_000)
        .equals("window.live", false);
    let readings = page.prop("latest").unwrap().as_array().unwrap().clone();
    assert_eq!(readings.len(), 2);
}

#[laravel::test]
async fn machine_readings_of_another_shops_machine_is_not_found(app: Application) {
    let f = fixture(&app).await;
    let elsewhere = Machine::factory().create().await.unwrap();
    app.get(path(&f, elsewhere.id))
        .acting_as(&f.owner)
        .await
        .assert_status(404);
}
