//! 022 AS2-16 to AS2-18: a scan finds the other networks of the shop by itself, searches those that
//! the owner added too, and tells how far it is.

use crate::common;
use crate::f022_common::adding;

use std::sync::Arc;
use std::time::Duration;

use adding::{Adding, history_of};
use app::support::fake::FakeNetworks;
use common::meter_shop::{IP, MAC, MAC2};
use laravel::testing::prelude::*;
use laravel::testing::{TestRequest, TestResponse};
use serde_json::{Value, json};

const OWN: &str = "192.168.1";
const FAR: &str = "192.168.50";
const FAR_IP: &str = "192.168.50.31";
const TYPED_IP: &str = "10.20.5.7";
const MAC3: &str = "AA:BB:CC:DD:EE:03";

/// A shop with a meter on its own network, one on a network that no broadcast reaches, and one on a
/// network that only the owner knows.
async fn on_three_networks(app: &Application) -> Adding {
    let t = Adding::new(app).await;
    t.put_plug(IP, MAC);
    t.put_plug(FAR_IP, MAC2);
    t.put_plug(TYPED_IP, MAC3);
    t.k.lan.beyond_broadcast(FAR_IP);
    t.k.lan.beyond_broadcast(TYPED_IP);
    around(app, &t, FakeNetworks::new(&[OWN], &[OWN, FAR]));
    t
}

fn around(app: &Application, t: &Adding, networks: FakeNetworks) {
    app.swap(t.k.drivers.clone().with_networks(Arc::new(networks)));
}

fn macs(found: &[Value]) -> Vec<&str> {
    found.iter().map(|f| f["mac"].as_str().unwrap()).collect()
}

fn asked(t: &Adding, request: TestRequest) -> TestRequest {
    request.acting_as(&t.owner).from(&t.meters)
}

async fn saved(app: &Application, t: &Adding, networks: &[&str]) -> TestResponse {
    let url = format!("/shops/{}/networks", t.k.shop.id);
    let put = asked(t, app.put(url));
    put.json(json!({ "networks": networks })).await
}

async fn shows(app: &Application, t: &Adding, networks: &[&str]) {
    let page = t.meters_page(app).await;
    page.assert_inertia().equals("networks", json!(networks));
}

#[laravel::test]
async fn f022_as2_16_a_scan_searches_the_networks_that_have_a_router(app: Application) {
    let t = on_three_networks(&app).await;
    let found = t.found().await;
    assert_eq!(macs(&found), [MAC, MAC2]);
    assert_eq!(found[1]["ip"], FAR_IP);
}

#[laravel::test]
async fn f022_as2_16_a_router_that_answers_for_everything_is_not_believed(app: Application) {
    let t = on_three_networks(&app).await;
    let networks = FakeNetworks::new(&[OWN], &[]).answering_for_all();
    around(&app, &t, networks);
    assert_eq!(macs(&t.found().await), [MAC]);
}

#[laravel::test]
async fn f022_as2_17_a_network_typed_once_is_in_every_later_scan(app: Application) {
    let t = on_three_networks(&app).await;
    let answer = saved(&app, &t, &["10.20.5", " 10.20.5.0/24 "]).await;
    answer.assert_redirect_to(&t.meters);
    shows(&app, &t, &["10.20.5.x"]).await;
    for _ in 0..2 {
        assert_eq!(macs(&t.found().await), [MAC, MAC2, MAC3]);
    }

    let entry = &history_of("shop").await[0];
    let said: Value = serde_json::from_str(&entry.data).unwrap();
    assert_eq!(said, json!({ "networks": ["10.20.5.x"], "was": [] }));
    assert_eq!(entry.actor_user_id, Some(t.owner.id));

    saved(&app, &t, &[]).await.assert_redirect_to(&t.meters);
    shows(&app, &t, &[]).await;
    assert_eq!(macs(&t.found().await), [MAC, MAC2]);
}

#[laravel::test]
async fn f022_as2_17_what_is_no_network_of_a_shop_is_refused(app: Application) {
    let t = on_three_networks(&app).await;
    let before = history_of("shop").await.len();
    for typed in ["8.8.8", "10.20", "washers"] {
        let answer = saved(&app, &t, &["10.20.5", typed]).await;
        let page = t.after(&app, &answer).await;
        let said = "Type the first three numbers of a network in your shop, as 10.20.5.";
        page.assert_inertia().equals("errors.networks", said);
    }
    let many: Vec<String> = (0..21).map(|n| format!("10.0.{n}")).collect();
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    let answer = saved(&app, &t, &many).await;
    let page = t.after(&app, &answer).await;
    let said = "A shop can have 20 other networks at most.";
    page.assert_inertia().equals("errors.networks", said);
    shows(&app, &t, &[]).await;
    assert_eq!(history_of("shop").await.len(), before);
}

#[laravel::test]
async fn f022_as2_17_the_same_networks_again_change_nothing(app: Application) {
    let t = on_three_networks(&app).await;
    saved(&app, &t, &["10.20.5"]).await;
    let before = history_of("shop").await.len();
    saved(&app, &t, &["10.20.5.x"]).await;
    assert_eq!(history_of("shop").await.len(), before);
}

#[laravel::test]
async fn f022_as2_18_the_page_is_told_which_network_is_searched(app: Application) {
    let t = on_three_networks(&app).await;
    let url = format!("/shops/{}/scan", t.k.shop.id);
    let progress = async || {
        let answer = asked(&t, app.get(url.clone())).await;
        answer.assert_ok();
        answer.json()
    };
    assert_eq!(progress().await, Value::Null);

    t.k.lan.hold_scans(true);
    let (found, during) = tokio::join!(t.found(), async {
        let mut during = Value::Null;
        for _ in 0..200 {
            during = progress().await;
            if during["of"] == 2 {
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        t.k.lan.hold_scans(false);
        during
    });
    assert_eq!(
        during,
        json!({ "network": "192.168.1.x", "done": 0, "of": 2 })
    );
    assert_eq!(found.len(), 2);
    assert_eq!(progress().await, Value::Null);
}
