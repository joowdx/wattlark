//! 019 FR-031: every list of machines has the washers first, then the dryers, each A to Z.

use crate::f010_common;

use app::models::{ApplianceProfile, Fitting, Machine, MachineKind, Meter, Shop};
use app::support::fake::channel_of;
use f010_common::f003::Pos;
use f010_common::{api_get, kit, sign_in};
use laravel::model::create;
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use serde_json::Value;

const ORDER: [&str; 5] = ["aqua", "Washer 1", "Zed", "Air", "Dryer 1"];

async fn machine(shop: &Shop, name: &str, kind: MachineKind) -> Machine {
    let profile = match kind {
        MachineKind::Washer => ApplianceProfile::shipped_id("general-washer", 1),
        MachineKind::Dryer => ApplianceProfile::shipped_id("general-dryer", 1),
    };
    create!(Machine {
        shop_id: shop.id,
        name: name.to_owned(),
        kind,
        profile_id: profile,
    })
    .await
    .unwrap()
}

/// "Washer 1" and "Dryer 1" of the shop, with three more added in no order.
async fn five(p: &Pos) -> Vec<Machine> {
    let mut all = vec![machine(&p.shop, "Zed", MachineKind::Washer).await];
    all.push(machine(&p.shop, "Air", MachineKind::Dryer).await);
    all.push(machine(&p.shop, "aqua", MachineKind::Washer).await);
    all.extend([p.dryer.clone(), p.washer.clone()]);
    all
}

fn names(list: Option<&Value>) -> Vec<String> {
    let list = list.and_then(Value::as_array).expect("a list of machines");
    let name = |m: &Value| m["name"].as_str().unwrap_or_default().to_owned();
    list.iter().map(name).collect()
}

#[laravel::test]
async fn f019_fr031_every_page_lists_washers_first_each_kind_a_to_z(app: Application) {
    let kit = kit().await;
    let p = &kit.pos;
    five(p).await;

    for page in ["status", "machines", "meters", "events"] {
        let shown = app
            .get(format!("/shops/{}/{page}", p.shop.id))
            .acting_as(&p.owner)
            .await
            .assert_inertia();
        assert_eq!(names(shown.prop("machines")), ORDER, "{page}");
        assert_eq!(names(shown.prop("frame.machines")), ORDER, "{page}");
    }
}

#[laravel::test]
async fn f019_fr031_the_api_and_the_attendants_app_get_the_same_order(app: Application) {
    let kit = kit().await;
    let p = &kit.pos;
    five(p).await;

    let listed = app
        .get(format!("/api/shops/{}/machines", p.shop.id))
        .acting_as(&p.owner)
        .await;
    listed.assert_ok();
    assert_eq!(names(Some(&listed.json())), ORDER);

    let token = sign_in(&app, "ana").await;
    let catalogue = api_get(&app, "/catalogue", &token).await.json();
    assert_eq!(names(catalogue.get("machines")), ORDER);
}

#[laravel::test]
async fn f019_fr031_meters_follow_their_machines_and_the_unassigned_come_last(app: Application) {
    let kit = kit().await;
    let p = &kit.pos;
    let meter = || Meter::factory().with_channels(1).recycle(&p.shop).create();
    let spare = meter().await.unwrap();
    let mut on = Vec::new();
    for machine in five(p).await {
        let meter = meter().await.unwrap();
        create!(Fitting {
            shop_id: p.shop.id,
            machine_id: machine.id,
            channel_id: channel_of(meter.id, 1),
            from_ms: 1,
        })
        .await
        .unwrap();
        on.push((machine.name, meter.id));
    }

    let page = app
        .get(format!("/shops/{}/meters", p.shop.id))
        .acting_as(&p.owner)
        .await
        .assert_inertia();
    let shown = page.prop("meters").and_then(Value::as_array).unwrap();
    let shown: Vec<Uuid> = shown
        .iter()
        .map(|d| d["id"].as_str().unwrap().parse().unwrap())
        .collect();
    let meter_of = |name: &str| on.iter().find(|(n, _)| n == name).unwrap().1;
    let mut expected: Vec<Uuid> = ORDER.into_iter().map(meter_of).collect();
    expected.push(spare.id);
    assert_eq!(shown, expected);
}
