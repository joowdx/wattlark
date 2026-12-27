//! The Machines screen and the accounts on Meters (005 AS1-4, AS1-5, AS3-1 to AS3-3, AS3-5),
//! validated on the server. A refused form is a redirect back with field errors, or `_form` and
//! `_code`; each form on the page shows its own.
use app::support::fake::{FakeMeter, MeterState, channel_of};
use laravel::str::Uuid;

use crate::common;

#[path = "f005_machines_accounts/account_screens.rs"]
mod account_screens;
#[path = "f005_machines_accounts/server_checks.rs"]
mod server_checks;

use std::sync::Arc;

use app::actions::accounts;
use app::actions::machine_channels;
use app::models::{Account, AccountStatus, AuditEntry, Machine, MachineKind, Meter, User};
use app::services::{AuditGate, Clock};
use common::meter_shop::{IP, MAC, MAC2};
use common::{Kit, PASSWORD, USERNAME, kit};
use laravel::inertia::AssertablePage;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

struct Scene {
    k: Kit,
    user: User,
}

/// An owner, a shop, and the app on the kit's fake LAN, key and clock.
async fn scene(app: &Application) -> Scene {
    let k = kit().await;
    let user = User::find(k.owner).await.unwrap().unwrap();
    app.swap(k.drivers.clone());
    app.swap(k.recorder.clone());
    app.swap(k.secrets.clone());
    app.swap_as(k.clock.clone() as Arc<dyn Clock>);
    Scene { k, user }
}

impl Scene {
    fn machines(&self) -> String {
        format!("/shops/{}/machines", self.k.shop.id)
    }

    /// Meters shows the accounts (019 US2).
    fn meters(&self) -> String {
        format!("/shops/{}/meters", self.k.shop.id)
    }

    /// Puts a meter on the network that takes [`USERNAME`] with `password`.
    fn put_meter(&self, ip: &str, mac: &str, password: &str) -> FakeMeter {
        let meter = MeterState::new(mac, USERNAME, password);
        self.k.lan.add(ip, meter)
    }

    async fn machine(&self, name: &str) -> Machine {
        create!(Machine {
            shop_id: self.k.shop.id,
            name: name.to_owned(),
            kind: MachineKind::Washer,
            profile_id: app::models::ApplianceProfile::shipped_id("general-washer", 1),
        })
        .await
        .unwrap()
    }

    /// "Washer 1" measured by a meter of the shop.
    async fn metered(&self) -> (Machine, Meter) {
        let m = self.machine("Washer 1").await;
        let p = Meter::factory()
            .with_channels(1)
            .recycle(&self.k.shop)
            .create()
            .await
            .unwrap();
        machine_channels::set(
            self.k.owner,
            &m,
            Some(channel_of(p.id, 1)),
            self.k.now(),
            &self.k.recorder,
        )
        .await
        .unwrap();
        (m, p)
    }
}

/// The last `n` audit entries, newest first, as `entity/action`.
async fn last_audit(n: u64) -> Vec<String> {
    AuditEntry::page(n, None)
        .await
        .unwrap()
        .into_iter()
        .map(|e| format!("{}/{}", e.entity, e.action))
        .collect()
}

async fn audit_count() -> usize {
    AuditEntry::query().get().await.unwrap().len()
}

fn row(page: &AssertablePage, list: &str, id: Uuid) -> Value {
    page.prop(list)
        .and_then(Value::as_array)
        .and_then(|rows| rows.iter().find(|r| r["id"] == json!(id)))
        .cloned()
        .unwrap_or_else(|| panic!("no {list} row {id}"))
}

fn errors(page: &AssertablePage) -> Value {
    page.prop("errors").cloned().unwrap_or(json!({}))
}

#[laravel::test]
async fn f005_as1_4_machines_add_one_and_refuse_a_taken_name(app: Application) {
    let s = scene(&app).await;
    let list = s.machines();
    app.get(&list)
        .acting_as(&s.user)
        .await
        .assert_inertia()
        .component("Machines")
        .equals("kinds", ["washer", "dryer"])
        .equals("machines", json!([]))
        .equals("meters", json!([]));

    let add = [("name", "Dryer 1"), ("kind", "dryer")];
    let r = app
        .post(&list)
        .acting_as(&s.user)
        .from(&list)
        .form(add)
        .await;
    r.assert_redirect_to(&list);
    let page = app
        .post(&list)
        .acting_as(&s.user)
        .from(&list)
        .form([("name", "Dryer 2"), ("kind", "dryer")])
        .follow_redirects()
        .await
        .assert_inertia();
    page.flash("success", "Dryer 2 added.")
        .first("machines", |m| {
            m.equals("name", "Dryer 1")
                .equals("kind", "dryer")
                .equals("active", true)
                .etc()
        });

    app.post(&list)
        .acting_as(&s.user)
        .from(&list)
        .form(add)
        .await
        .assert_redirect_back_with_errors(&["name", "_code"])
        .assert_session_has_input("name", "Dryer 1")
        .assert_session_has_input("kind", "dryer");
    let page = app
        .post(&list)
        .acting_as(&s.user)
        .from(&list)
        .form(add)
        .follow_redirects()
        .await
        .assert_inertia();
    page.equals("errors._code", "name_taken")
        .has("errors.name")
        .has_count("machines", 2);
}

#[laravel::test]
async fn f005_as3_1_rename_deactivate_and_reactivate_machine(app: Application) {
    let s = scene(&app).await;
    let (m, p) = s.metered().await;
    let list = s.machines();
    let page = app.get(&list).acting_as(&s.user).await.assert_inertia();
    page.component("Machines");
    let r = row(&page, "machines", m.id);
    assert_eq!(
        (&r["name"], &r["active"], &r["channel_id"]),
        (
            &json!("Washer 1"),
            &json!(true),
            &json!(channel_of(p.id, 1))
        )
    );

    let edit = format!("/machines/{}", m.id);
    let save = async |name: &str, active: &str| {
        app.patch(&edit)
            .acting_as(&s.user)
            .from(&list)
            .form([("name", name), ("active", active)])
            .follow_redirects()
            .await
            .assert_inertia()
    };
    app.patch(&edit)
        .acting_as(&s.user)
        .from(&list)
        .form([("name", "Washer A"), ("active", "1")])
        .await
        .assert_redirect_to(&list);
    let page = save("Washer A", "1").await;
    page.flash("success", "Machine saved.");
    assert_eq!(row(&page, "machines", m.id)["name"], "Washer A");

    let page = save("Washer A", "0").await;
    assert_eq!(row(&page, "machines", m.id)["active"], false);
    let page = save("Washer A", "1").await;
    assert_eq!(row(&page, "machines", m.id)["active"], true);
    assert_eq!(
        last_audit(3).await,
        ["machine/update", "machine/update", "machine/update"]
    );
}

#[laravel::test]
async fn f005_as3_2_move_meter_with_confirm_two_audit_entries(app: Application) {
    let s = scene(&app).await;
    let (a, p) = s.metered().await;
    let b = s.machine("Washer 2").await;
    let list = s.machines();

    // Machine B's meter picker names the machine holding each meter, for the confirm step.
    let page = app.get(&list).acting_as(&s.user).await.assert_inertia();
    page.has_count("meters", 1)
        .equals("meters.0.channel_id", channel_of(p.id, 1))
        .equals("meters.0.mac", &p.mac)
        .equals("meters.0.machine_id", a.id);
    assert_eq!(row(&page, "machines", b.id)["name"], "Washer 2");

    let before = audit_count().await;
    let page = app
        .put(format!("/machines/{}/channel", b.id))
        .acting_as(&s.user)
        .from(&list)
        .form([
            ("channel_id", channel_of(p.id, 1).to_string()),
            ("move", "1".into()),
        ])
        .follow_redirects()
        .await
        .assert_inertia();
    assert_eq!(errors(&page), json!({}));
    page.flash("success", "Meter fitted to Washer 2.");
    assert_eq!(
        row(&page, "machines", b.id)["channel_id"],
        json!(channel_of(p.id, 1))
    );
    assert_eq!(row(&page, "machines", a.id)["channel_id"], Value::Null);
    assert_eq!(audit_count().await, before + 2);
    assert_eq!(
        last_audit(2).await,
        ["assignment/assign", "assignment/unassign"]
    );
}

#[laravel::test]
async fn f005_as3_3_assign_held_meter_without_move_names_holder(app: Application) {
    let s = scene(&app).await;
    let (a, p) = s.metered().await;
    let b = s.machine("Washer 2").await;
    let list = s.machines();
    let before = audit_count().await;

    // A stale page or no script: no `move`, so the assignment is refused and the row says who holds it.
    let page = app
        .put(format!("/machines/{}/channel", b.id))
        .acting_as(&s.user)
        .from(&list)
        .form([
            ("channel_id", channel_of(p.id, 1).to_string()),
            ("move", "0".into()),
        ])
        .follow_redirects()
        .await
        .assert_inertia();
    page.equals("errors._code", "channel_taken")
        .satisfies("errors.channel_id", |m: String| m.contains("Washer 1"));
    assert_eq!(
        row(&page, "machines", a.id)["channel_id"],
        json!(channel_of(p.id, 1))
    );
    assert_eq!(audit_count().await, before);

    // Taking a meter off: the empty choice.
    let page = app
        .put(format!("/machines/{}/channel", a.id))
        .acting_as(&s.user)
        .from(&list)
        .form([("channel_id", ""), ("move", "0")])
        .follow_redirects()
        .await
        .assert_inertia();
    page.flash("success", "Meter taken off.");
    assert_eq!(row(&page, "machines", a.id)["channel_id"], Value::Null);
}
