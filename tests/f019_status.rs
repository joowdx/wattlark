//! 019 User Story 4 on the server: every plug on Status names its account, a plug is fitted from the
//! page the owner is on, and a next step is an address whose words the page has.

mod common;

use app::models::{Account, AuditEntry, GapCause, Machine, Plug};
use app::services::{PlugLive, PollState};
use common::plug_shop::{PlugShop, plug_shop};
use common::{USERNAME, data, last_audit_of};
use laravel::inertia::AssertablePage;
use laravel::str::Uuid;
use laravel::testing::TestRequest;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

impl PlugShop {
    fn page(&self, name: &str) -> String {
        format!("/shops/{}/{name}", self.k.shop.id)
    }

    async fn machine(&self, name: &str) -> Machine {
        let name = name.to_owned();
        Machine::factory()
            .recycle(&self.k.shop)
            .state(move |m, _| m.name(name.clone()))
            .create()
            .await
            .unwrap()
    }

    /// A plug on no machine.
    async fn spare(&self, enabled: bool) -> Plug {
        Plug::factory()
            .recycle(&self.k.shop)
            .recycle(&self.account)
            .state(move |p, _| p.enabled(enabled))
            .create()
            .await
            .unwrap()
    }

    /// Fits `plug` to `machine` from the page at `from`, as the form does: without `move`.
    fn fit(&self, app: &Application, from: &str, machine: &Machine, plug: &Plug) -> TestRequest {
        app.put(format!("/machines/{}/plug", machine.id))
            .acting_as(&self.owner)
            .from(from)
            .form([("device_id", plug.id.to_string())])
    }

    async fn status(&self, app: &Application) -> AssertablePage {
        app.get(self.page("status"))
            .acting_as(&self.owner)
            .await
            .assert_inertia()
    }
}

/// The page's row of the machine `id`.
fn machine_of(page: &AssertablePage, id: Uuid) -> Value {
    let machines = page.prop("machines").and_then(Value::as_array).unwrap();
    let row = machines.iter().find(|m| m["id"] == json!(id));
    row.cloned().unwrap_or_else(|| panic!("no machine {id}"))
}

#[laravel::test]
async fn f019_as4_4_every_plug_on_status_names_its_account(app: Application) {
    let s = plug_shop(&app).await;
    let dryer = s.machine("Dryer 2").await;
    let fitted = s.spare(true).await;
    let status = s.page("status");
    s.fit(&app, &status, &dryer, &fitted)
        .await
        .assert_redirect_to(&status);
    let other = Account::factory()
        .recycle(&s.k.shop)
        .state(|a, _| a.username("other@example.com"))
        .create()
        .await
        .unwrap();
    let spare = Plug::factory()
        .recycle(&s.k.shop)
        .recycle(&other)
        .create()
        .await
        .unwrap();

    let page = s.status(&app).await;
    let device = &machine_of(&page, dryer.id)["device"];
    assert_eq!(device["id"], json!(fitted.id));
    assert_eq!(
        device["account"],
        json!({ "id": s.account.id, "login": USERNAME })
    );
    page.has_count("unassigned", 1)
        .equals("unassigned.0.id", spare.id)
        .equals(
            "unassigned.0.account",
            json!({ "id": other.id, "login": "other@example.com" }),
        );
}

#[laravel::test]
async fn f019_as4_4_fitting_a_plug_comes_back_to_the_page_it_was_done_on(app: Application) {
    let s = plug_shop(&app).await;
    for page in ["status", "machines"] {
        let dryer = s.machine(&format!("Dryer on {page}")).await;
        let plug = s.spare(true).await;
        let from = s.page(page);
        let fitted = s.fit(&app, &from, &dryer, &plug).await;
        fitted.assert_redirect_to(&from);
        app.get(&from)
            .acting_as(&s.owner)
            .with_cookies_from(&fitted)
            .await
            .assert_inertia()
            .flash("success", format!("Plug fitted to {}.", dryer.name));

        let entry = last_audit_of("assignment").await;
        assert_eq!(entry.action, "assign");
        assert_eq!(entry.actor_user_id, Some(s.k.owner));
        let data = data(&entry);
        assert_eq!(data["machine_id"], json!(dryer.id));
        assert_eq!(data["device_id"], json!(plug.id));
    }
}

#[laravel::test]
async fn f019_as4_7_the_present_plug_comes_off_and_is_unassigned(app: Application) {
    let s = plug_shop(&app).await;
    let washer = s.machine("Washer 7").await;
    let (old, new) = (s.spare(true).await, s.spare(true).await);
    let status = s.page("status");
    s.fit(&app, &status, &washer, &old).await;
    s.fit(&app, &status, &washer, &new)
        .await
        .assert_redirect_to(&status);

    let page = s.status(&app).await;
    assert_eq!(machine_of(&page, washer.id)["device"]["id"], json!(new.id));
    page.has_count("unassigned", 1)
        .equals("unassigned.0.id", old.id);
}

#[laravel::test]
async fn f019_as4_7_a_plug_fitted_elsewhere_meanwhile_is_refused_by_that_name(app: Application) {
    let s = plug_shop(&app).await;
    let (washer, dryer) = (s.machine("Washer 7").await, s.machine("Dryer 2").await);
    let plug = s.spare(true).await;
    let status = s.page("status");
    s.fit(&app, &status, &washer, &plug).await;
    let before = AuditEntry::query().get().await.unwrap().len();

    let refused = s.fit(&app, &status, &dryer, &plug).await;
    refused.assert_redirect_to(&status);
    let page = app
        .get(&status)
        .acting_as(&s.owner)
        .with_cookies_from(&refused)
        .await
        .assert_inertia();
    page.equals("errors._code", "device_assigned_elsewhere")
        .satisfies("errors.device_id", |m: String| m.contains("Washer 7"))
        .missing_flash("success");
    assert_eq!(machine_of(&page, washer.id)["device"]["id"], json!(plug.id));
    assert_eq!(machine_of(&page, dryer.id)["device"], Value::Null);
    let after = AuditEntry::query().get().await.unwrap().len();
    assert_eq!(after, before);
}

#[laravel::test]
async fn a_disabled_plug_can_be_fitted_and_its_machine_is_disabled(app: Application) {
    let s = plug_shop(&app).await;
    let dryer = s.machine("Dryer 2").await;
    let plug = s.spare(false).await;
    s.fit(&app, &s.page("status"), &dryer, &plug).await;

    let page = s.status(&app).await;
    let row = machine_of(&page, dryer.id);
    assert_eq!(row["device"]["id"], json!(plug.id));
    assert_eq!(row["status"]["code"], "disabled");
}

/// The page has the words for each cause (research R13).
#[laravel::test]
async fn a_next_step_is_an_address_without_a_text(app: Application) {
    let s = plug_shop(&app).await;
    let dryer = s.machine("Dryer 2").await;
    let plug = s.spare(true).await;
    s.fit(&app, &s.page("status"), &dryer, &plug).await;
    let feed = s.k.recorder.live();
    let offline = PlugLive {
        shop: s.k.shop.id,
        account: Some(s.account.id),
        machine: Some(dryer.id),
        state: PollState::Gap,
        gap_cause: Some(GapCause::PlugUnreachable),
        since_ms: s.k.now() - 60_000,
        ip: None,
        last_reading: None,
        tick_mono: 0,
        status: None,
    };
    feed.update(plug.id, || offline, |_| {});

    let next = json!({ "href": s.page("plugs#scan") });
    let live = feed.get(plug.id).unwrap().status.unwrap();
    assert_eq!(serde_json::to_value(live).unwrap()["next"], next);
    let page = s.status(&app).await;
    assert_eq!(machine_of(&page, dryer.id)["status"]["next"], next);
}
