//! US5: the readings page, the plugs page and the event list use the status page's words.
use app::models::{Event, EventKind, GapCause};

use super::*;

async fn gap(f: &Fixture, cause: GapCause, started_ms: i64) -> Uuid {
    create!(Event {
        shop_id: f.shop.id,
        device_id: Some(f.plug.id),
        machine_id: Some(f.machine.id),
        kind: EventKind::Gap,
        cause: Some(cause),
        started_ms,
        ended_ms: None,
        detail: String::new(),
        actor_user_id: None,
    })
    .await
    .unwrap()
    .id
}

async fn offline(app: &Application, f: &Fixture, cause: GapCause) {
    let live = PlugLive {
        gap_cause: Some(cause),
        ..f.live(PollState::Gap, f.now - 5 * MIN)
    };
    publish(app, f.plug.id, live).await;
}

#[laravel::test]
async fn f009_as5_1_the_readings_page_says_what_the_status_page_says(app: Application) {
    let f = fixture(&app).await;
    offline(&app, &f, GapCause::PlugUnreachable).await;

    let path = format!("/shops/{}/machines/{}/readings", f.shop.id, f.machine.id);
    let page = open(&app, &f.owner, &path).await;
    let on_readings = page.prop("machine.status").unwrap().clone();
    assert_eq!(on_readings["code"], "offline");
    assert_eq!(on_readings, status_of(&app, &f, "Washer 1").await);
}

#[laravel::test]
async fn f009_as5_2_a_gap_reads_plug_offline_or_no_reading_by_its_side(app: Application) {
    let f = fixture(&app).await;
    let plug_side = gap(&f, GapCause::PlugUnreachable, f.now - 20 * MIN).await;
    let server_side = gap(&f, GapCause::ServerOffline, f.now - 10 * MIN).await;

    let page = open(&app, &f.owner, &format!("/shops/{}/events", f.shop.id)).await;
    let events = page.prop("events").unwrap().as_array().unwrap().clone();
    let word = |id: Uuid| {
        events
            .iter()
            .find(|e| e["id"] == serde_json::json!(id))
            .unwrap()["word"]
            .clone()
    };
    assert_eq!(word(plug_side), "Plug offline");
    assert_eq!(word(server_side), "No reading");

    offline(&app, &f, GapCause::ServerOffline).await;
    let page = open(&app, &f.owner, &format!("/shops/{}/plugs", f.shop.id)).await;
    page.equals("devices.0.state", "gap")
        .equals("devices.0.word", "No reading");
}

#[laravel::test]
async fn f009_as5_3_plug_words_say_online_offline_switched_off(app: Application) {
    let f = fixture(&app).await;
    let page = open(&app, &f.owner, &format!("/shops/{}/plugs", f.shop.id)).await;
    page.equals("labels.states.recording", "Online")
        .equals("labels.states.gap", "Offline")
        .equals("labels.states.relay_off", "Switched off")
        .equals("labels.states.disabled", "Disabled")
        .equals("labels.kinds.gap", "Plug offline")
        .equals("labels.kinds.relay_off", "Switched off");

    offline(&app, &f, GapCause::PlugUnreachable).await;
    let page = open(&app, &f.owner, &format!("/shops/{}/plugs", f.shop.id)).await;
    page.equals("devices.0.word", "Offline");
}
