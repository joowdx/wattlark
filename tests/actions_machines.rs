//! Machine, assignment and account actions (001 FR-004, FR-020): each writes one audit entry and
//! refuses what the old API refused, with the same codes.

mod common;

use app::actions::accounts;
use app::actions::machine_plugs;
use app::actions::machines::{self, MachineChanges, NewMachine};
use app::models::{Assignment, Machine, MachineKind, Plug, Shop};
use app::services::Secret;
use common::{PASSWORD, data, kit, last_audit, last_audit_of, refused};
use laravel::testing::prelude::*;

fn washer(name: &str) -> NewMachine {
    NewMachine {
        name: name.into(),
        kind: MachineKind::Washer,
        profile_id: None,
    }
}

#[laravel::test]
async fn f001_fr004_machines_are_created_renamed_and_retired(_app: Application) {
    let k = kit().await;
    let m = machines::create(k.owner, k.shop.id, washer("W1"))
        .await
        .unwrap();
    assert!(m.active);
    let e = last_audit().await;
    assert_eq!(
        (e.entity.as_str(), e.action.as_str()),
        ("machine", "create")
    );
    assert_eq!(
        data(&e),
        serde_json::json!({
            "name": "W1",
            "kind": "washer",
            "profile_id": app::models::ApplianceProfile::shipped_id("general-washer", 2),
        })
    );

    assert_eq!(
        refused(machines::create(k.owner, k.shop.id, washer("W1")).await),
        (409, "name_taken")
    );
    let other = Shop::factory().create().await.unwrap();
    machines::create(k.owner, other.id, washer("W1"))
        .await
        .unwrap();

    let retire = MachineChanges {
        active: Some(false),
        ..Default::default()
    };
    let m = machines::update(k.owner, m, retire).await.unwrap();
    assert!(!m.active);
    assert_eq!(m.name, "W1");
    assert_eq!(
        data(&last_audit().await),
        serde_json::json!({ "active": false })
    );
}

#[laravel::test]
async fn f001_fr004_a_machine_has_one_plug_at_a_time(_app: Application) {
    let k = kit().await;
    let m = Machine::factory().recycle(&k.shop).create().await.unwrap();
    let m2 = Machine::factory().recycle(&k.shop).create().await.unwrap();
    let a = Plug::factory().recycle(&k.shop).create().await.unwrap();
    let b = Plug::factory().recycle(&k.shop).create().await.unwrap();
    let t = k.now();

    machine_plugs::set(k.owner, &m, Some(a.id), t, &k.recorder)
        .await
        .unwrap();
    assert_eq!(last_audit_of("assignment").await.action, "assign");
    // The same plug again changes nothing.
    let last = last_audit_of("assignment").await.id;
    machine_plugs::set(k.owner, &m, Some(a.id), t, &k.recorder)
        .await
        .unwrap();
    assert_eq!(last_audit_of("assignment").await.id, last);

    assert_eq!(
        refused(machine_plugs::set(k.owner, &m2, Some(a.id), t, &k.recorder).await),
        (409, "device_assigned_elsewhere")
    );

    machine_plugs::set(k.owner, &m, Some(b.id), t + 1, &k.recorder)
        .await
        .unwrap();
    let d = data(&last_audit_of("assignment").await);
    assert_eq!(
        (d["device_id"].as_str(), d["replaced_device_id"].as_str()),
        (
            Some(b.id.to_string().as_str()),
            Some(a.id.to_string().as_str())
        )
    );
    let open: Vec<_> = Assignment::query()
        .filter(Assignment::to_ms.is_null())
        .get()
        .await
        .unwrap()
        .iter()
        .map(|r| r.device_id)
        .collect();
    assert_eq!(open, vec![b.id]);

    machine_plugs::set(k.owner, &m, None, t + 2, &k.recorder)
        .await
        .unwrap();
    assert_eq!(last_audit_of("assignment").await.action, "unassign");
    assert!(
        !Assignment::query()
            .filter(Assignment::to_ms.is_null())
            .exists()
            .await
            .unwrap()
    );

    let elsewhere = Shop::factory().create().await.unwrap();
    let foreign = Plug::factory().recycle(&elsewhere).create().await.unwrap();
    assert_eq!(
        refused(machine_plugs::set(k.owner, &m, Some(foreign.id), t, &k.recorder).await),
        (400, "invalid")
    );
}

#[laravel::test]
async fn f001_fr020_account_passwords_are_sealed_and_never_audited(_app: Application) {
    let k = kit().await;
    let a = k.account(k.shop.id, "a@example.test").await;
    let open = k
        .secrets
        .open(a.id, &a.password_ct, &a.password_nonce)
        .unwrap();
    assert_eq!(open.expose(), PASSWORD);
    let e = last_audit().await;
    assert_eq!(data(&e)["password"], "<set>");
    assert!(!e.data.contains(PASSWORD));

    let again = accounts::NewAccount {
        vendor: a.vendor,
        username: a.username.clone(),
        password: Secret::new("x".into()),
    };
    assert_eq!(
        refused(accounts::create(k.owner, k.shop.id, again, &k.secrets, k.now()).await),
        (409, "username_taken")
    );

    let a = accounts::set_password(
        k.owner,
        &a,
        Secret::new("new-one".into()),
        &k.secrets,
        &k.recorder,
        k.now(),
    )
    .await
    .unwrap();
    let open = k
        .secrets
        .open(a.id, &a.password_ct, &a.password_nonce)
        .unwrap();
    assert_eq!(open.expose(), "new-one");
    let e = last_audit().await;
    assert_eq!(
        (e.action.as_str(), data(&e)),
        ("set_password", serde_json::json!({ "password": "<set>" }))
    );
}
