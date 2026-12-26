//! 022 US1: the Meters page tells of meters only, each with how it signs in. A new password is
//! tried before it is saved, and a refused one is one way out to the field for it.

mod f001_recorder_common;
#[path = "f022_common/page.rs"]
mod page;

use app::models::{Account, AccountStatus, AuditEntry, Meter, PasswordStatus, Shop, User};
use app::services::DriverError;
use app::support::fake::{
    Behaviour, FAKE_NO_SIGN_IN, FAKE_OWN_PASSWORD, FAKE_THREE_CHANNELS, FAKE_TWO_CHANNELS,
    MeterState,
};
use f001_recorder_common::*;
use laravel::model::update;
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use page::*;
use serde_json::{Value, json};

const CHANGED: &str = "changed-in-the-app-9";
const WRONG: &str = "not-the-password-1";
const REFUSED: &str = "The meter refused this password.";
const LOCKED: &str =
    "Too many wrong passwords. The meter is locked for a while. Try again in 5 minutes.";
const UNTRIED: &str = "Password saved. No meter answered, so it could not be tried.";

#[rustfmt::skip]
const ROW: [&str; 18] = [
    "account_id", "app", "channels", "enabled", "has_switch", "id", "ip", "kind", "mac", "maker", "model", "name",
    "open", "password_needed", "password_set_ms", "sign_in", "state", "word",
];

fn keys(of: &Value) -> Vec<&str> {
    let mut keys: Vec<&str> = of.as_object().unwrap().keys().map(String::as_str).collect();
    keys.sort_unstable();
    keys
}

#[laravel::test]
async fn f022_as1_2_the_page_lists_only_meters(app: Application) {
    let p = Page::new(&app).await;
    let account = p.account(TAPO_USERNAME).await;
    p.account("unused@example.test").await;
    let page = p.get(&p.path("meters")).await.assert_inertia();
    page.has_count("meters", 0).has_count("accounts", 2);

    let tapo = p.with_account(&account, 1).await;
    let clamp = p
        .without_account(FAKE_THREE_CHANNELS, 2, OWN_PASSWORD)
        .await;
    clamp.meter.set(|m| m.channels[1].power_w = -200.0);
    let open = p.without_account(FAKE_NO_SIGN_IN, 3, "").await;
    let named = Meter::query().filter(Meter::id.eq(clamp.device));
    update!(named {
        name: Some("Dryers".to_owned())
    })
    .await
    .unwrap();
    p.t.run_secs(2).await;

    let page = p.get(&p.path("meters")).await.assert_inertia();
    page.component("Meters")
        .has_count("meters", 3)
        .equals("server_now_ms", p.t.now())
        .equals("threshold_ms", 10_000)
        .contains(
            "supported",
            json!({ "maker": "Simulated", "model": "P110M", "tried": true }),
        )
        .contains(
            "supported",
            json!({ "maker": "Simulated", "model": "Clamp 3", "tried": false }),
        );
    assert_eq!(
        keys(&page.prop("accounts").unwrap()[0]),
        ["id", "maker", "username"]
    );

    let row = p.row(clamp.device).await;
    assert_eq!(keys(&row), ROW);
    for (key, value) in [
        ("mac", json!(mac(2))),
        ("ip", json!(ip(2))),
        ("maker", json!("Simulated")),
        ("model", json!("Clamp 3")),
        ("kind", json!("clamp")),
        ("name", json!("Dryers")),
        ("app", json!("the Simulated app")),
        ("state", json!("recording")),
    ] {
        assert_eq!(row[key], value, "{key}");
    }
    let last = |power_w| json!({ "ts_ms": p.t.now(), "power_w": power_w });
    for (at, power_w) in [2.0, 200.0, 2.0].into_iter().enumerate() {
        let number = i64::try_from(at).unwrap() + 1;
        let channel = json!({
            "id": clamp.channel(number), "number": number, "machine_id": clamp.machines[at],
            "reversed": number == 2, "last_reading": last(power_w),
        });
        assert_eq!(row["channels"][at], channel);
    }
    assert_eq!(p.row(tapo.device).await["kind"], "plug");
    assert_eq!(p.row(open.device).await["model"], "Plug 0");
    p.t.stop().await;
}

#[laravel::test]
async fn f022_as1_3_a_meter_shows_its_account_and_who_shares_it(app: Application) {
    let p = Page::new(&app).await;
    let account = p.account(TAPO_USERNAME).await;
    let other = p.account("other@example.test").await;
    let (one, two) = (
        p.with_account(&account, 1).await,
        p.with_account(&account, 2).await,
    );
    p.with_account(&other, 3).await;

    let page = p.get(&p.path("meters")).await.assert_inertia();
    page.contains(
        "accounts",
        json!({ "id": account.id, "maker": "Simulated", "username": TAPO_USERNAME }),
    );
    let row = p.row(one.device).await;
    assert_eq!(row["sign_in"], "account");
    assert_eq!(row["account_id"], json!(account.id));
    assert_eq!(row["password_set_ms"], account.password_set_ms);
    assert_eq!(
        (&row["password_needed"], &row["open"]),
        (&json!(false), &json!(false))
    );

    // Those a new password would count for, by their machines.
    let rows = p.rows().await;
    let sharing = rows.iter().filter(|r| r["account_id"] == json!(account.id));
    let machines: Vec<&Value> = sharing.map(|r| &r["channels"][0]["machine_id"]).collect();
    assert_eq!(machines.len(), 2);
    for of in [&one, &two] {
        assert!(machines.contains(&&json!(of.machines[0])));
    }

    update!(Account::query().filter(Account::id.eq(account.id)) { status: AccountStatus::NeedsPassword })
        .await
        .unwrap();
    assert_eq!(p.row(two.device).await["password_needed"], true);
    p.t.stop().await;
}

/// `data-model.md` "Of a sign-in": the model, whether a password is stored, whether it is open and
/// what became of the password; then what the row tells.
#[laravel::test]
async fn f022_as1_5_every_way_to_sign_in_is_told(app: Application) {
    use PasswordStatus::{NeedsPassword, Ok};
    let p = Page::new(&app).await;
    let set_ms = p.t.now() - 60_000;
    #[rustfmt::skip]
    let cases = [
        // model, password, open, status -> kind, switch, sign-in, needed, open
        (FAKE_NO_SIGN_IN, false, false, Ok, ("plug", false, "none", false, false)),
        (FAKE_OWN_PASSWORD, true, false, Ok, ("wired", true, "password", false, false)),
        (FAKE_OWN_PASSWORD, true, false, NeedsPassword, ("wired", true, "password", true, false)),
        (FAKE_OWN_PASSWORD, false, false, Ok, ("wired", true, "password", true, false)),
        (FAKE_OWN_PASSWORD, false, false, NeedsPassword, ("wired", true, "password", true, false)),
        (FAKE_OWN_PASSWORD, false, true, Ok, ("wired", true, "password", false, true)),
        (FAKE_OWN_PASSWORD, true, true, Ok, ("wired", true, "password", false, true)),
        (FAKE_THREE_CHANNELS, true, false, Ok, ("clamp", false, "password", false, false)),
        (FAKE_THREE_CHANNELS, false, true, Ok, ("clamp", false, "password", false, true)),
    ];
    for (n, (model, has_one, open, status, told)) in (1..).zip(cases) {
        let id = Meter::factory()
            .with_channels(1)
            .recycle(&p.shop)
            .create()
            .mac(mac(n))
            .model(model)
            .account_id(None::<Uuid>)
            .password_ct(has_one.then(|| vec![1; 32]))
            .password_nonce(has_one.then(|| vec![1; 24]))
            .password_set_ms(has_one.then_some(set_ms))
            .password_status(status)
            .open(open)
            .await
            .unwrap()
            .id;
        let row = p.row(id).await;
        let (kind, switch, sign_in, needed, open) = told;
        for (key, value) in [
            ("kind", json!(kind)),
            ("has_switch", json!(switch)),
            ("sign_in", json!(sign_in)),
            ("password_needed", json!(needed)),
            ("open", json!(open)),
            ("password_set_ms", json!(has_one.then_some(set_ms))),
            ("account_id", Value::Null),
        ] {
            assert_eq!(row[key], value, "{key} of case {n}");
        }
    }
    p.t.stop().await;
}

/// With the real makers, since the simulated one is not called tapo.
#[laravel::test]
async fn f022_fr028_no_name_of_the_program_is_shown(app: Application) {
    let owner = User::factory().create().await.unwrap();
    let shop = Shop::factory().create().await.unwrap();
    let meter = Meter::factory().with_channels(1).recycle(&shop).create();
    let meter = meter.driver("tapo").await.unwrap();
    let path = format!("/shops/{}/meters", meter.shop_id);
    let page = app.get(path).acting_as(&owner).await;
    page.assert_dont_see("tapo");
    page.assert_inertia()
        .equals("meters.0.maker", "Tapo")
        .equals("meters.0.model", "P110M");
}

#[laravel::test]
async fn f022_as1_4_only_the_owner_sees_meters_and_sets_passwords(app: Application) {
    let p = Page::new(&app).await;
    let account = p.account(TAPO_USERNAME).await;
    let own = p.without_account(FAKE_OWN_PASSWORD, 1, OWN_PASSWORD).await;
    let attendant = User::factory().attendant(p.shop.id).create().await.unwrap();
    let before = stored(&account, own.device).await;

    let meters = p.path("meters");
    app.get(&meters).await.assert_redirect_to("/login");
    for path in [meters.clone(), format!("/api{meters}")] {
        let page = app.get(path).acting_as(&attendant).await;
        page.assert_status(403);
    }
    let body = json!({ "password": CHANGED });
    for to in [of_account(&account), of_meter(own.device)] {
        app.put(&to).await.assert_redirect_to("/login");
        for path in [to.clone(), format!("/api{to}")] {
            let put = app.put(path).acting_as(&attendant).json(&body).await;
            put.assert_status(403);
        }
    }
    assert_eq!(stored(&account, own.device).await, before);
    p.t.stop().await;
}

/// The entries of new passwords in the change history, the newest first.
async fn passwords_set() -> Vec<AuditEntry> {
    let mut all = AuditEntry::page(u64::MAX, None).await.unwrap();
    all.retain(|entry| entry.action == "set_password");
    all
}

/// For an account, whose first meter is gone, and for a password of the meter's own.
#[laravel::test]
async fn f022_as1_4_a_new_password_is_tried_once_and_then_used_by_all(app: Application) {
    let p = Page::new(&app).await;
    let account = p.account(TAPO_USERNAME).await;
    let shared = [
        p.with_account(&account, 1).await,
        p.with_account(&account, 2).await,
        p.with_account(&account, 3).await,
    ];
    let own = [p.without_account(FAKE_TWO_CHANNELS, 4, OWN_PASSWORD).await];
    p.t.lan.remove(&ip(1));
    for (to, meters) in [
        (of_account(&account), &shared[1..]),
        (of_meter(own[0].device), &own[..]),
    ] {
        for one in meters {
            one.meter.set(|m| m.password = CHANGED.into());
        }
        p.t.run_secs(1).await;
        let calls = || meters.iter().map(|m| m.meter.calls());
        let before: Vec<u64> = calls().collect();
        let entries = passwords_set().await.len();

        let saved = p.save(&to, CHANGED).await;
        saved.assert_redirect_to(p.path("meters"));
        let tried = calls().zip(before).filter(|(now, before)| now > before);
        assert_eq!(tried.count(), 1, "{to}: on the first that answers");
        let history = passwords_set().await;
        assert_eq!(history.len(), entries + 1);
        assert_eq!(history[0].actor_user_id, Some(p.t.owner.id));
        let page = p.after(&saved).await.assert_inertia();
        page.flash("success", "Password saved.");

        let saved_ms = p.t.now();
        p.t.run_secs(2).await;
        for one in meters {
            assert!(readings_since(one.device, saved_ms).await > 0, "{to}");
            let row = p.row(one.device).await;
            assert_eq!(row["password_set_ms"], saved_ms);
            assert_eq!(row["password_needed"], false);
        }
        let again = p.api_save(&to, CHANGED).await;
        again.assert_ok().assert_json_path("tried", true);
    }
    p.t.stop().await;
}

#[laravel::test]
async fn f022_as1_4_a_refused_password_is_not_saved(app: Application) {
    let p = Page::new(&app).await;
    let account = p.account(TAPO_USERNAME).await;
    let shared = p.with_account(&account, 1).await;
    let own = p.without_account(FAKE_OWN_PASSWORD, 2, OWN_PASSWORD).await;
    p.t.run_secs(1).await;
    let before = stored(&account, own.device).await;

    for (code, text) in [("password_refused", REFUSED), ("locked", LOCKED)] {
        if code == "locked" {
            for one in [&shared, &own] {
                one.meter
                    .set(|m| m.behaviour = Behaviour::Fail(DriverError::Locked));
            }
        }
        for to in [of_account(&account), of_meter(own.device)] {
            let page = p.after(&p.save(&to, WRONG).await).await.assert_inertia();
            page.equals("errors._code", code)
                .equals("errors.password", text);
            let answer = p.api_save(&to, WRONG).await;
            answer
                .assert_status(422)
                .assert_json_path("error", code)
                .assert_json_path("fields.password", text);
        }
    }
    assert_eq!(stored(&account, own.device).await, before);
    p.t.stop().await;
}

/// Another meter that got the address of a known one never sees the password.
#[laravel::test]
async fn f022_as1_4_a_password_that_no_meter_could_try_is_saved(app: Application) {
    let p = Page::new(&app).await;
    let account = p.account(TAPO_USERNAME).await;
    let shared = p.with_account(&account, 1).await;
    let own = p.without_account(FAKE_OWN_PASSWORD, 2, OWN_PASSWORD).await;
    p.t.run_secs(1).await;
    let gone = [1, 2].map(|n| p.t.lan.remove(&ip(n)).unwrap());
    let strangers = [
        MeterState::new(&mac(8), TAPO_USERNAME, CHANGED),
        MeterState::of(FAKE_OWN_PASSWORD, &mac(9), CHANGED),
    ];
    let strangers = [1, 2].map(|n| p.t.lan.add(&ip(n), strangers[usize::from(n) - 1].clone()));

    for to in [of_account(&account), of_meter(own.device)] {
        let page = p.after(&p.save(&to, CHANGED).await).await.assert_inertia();
        page.flash("success", UNTRIED);
        let answer = p.api_save(&to, CHANGED).await;
        answer.assert_ok().assert_json_path("tried", false);
    }
    assert!(strangers.iter().all(|m| m.calls() == 0));

    let back_ms = p.t.now();
    for (n, meter) in [1, 2].into_iter().zip(gone) {
        let mut state = meter.state().clone();
        state.password = CHANGED.into();
        p.t.lan.add(&ip(n), state);
    }
    p.t.run_secs(2).await;
    for one in [&shared, &own] {
        assert!(readings_since(one.device, back_ms).await > 0);
    }
    p.t.stop().await;
}

#[laravel::test]
async fn f022_as1_4_a_meter_without_a_password_of_its_own_takes_none(app: Application) {
    let p = Page::new(&app).await;
    let account = p.account(TAPO_USERNAME).await;
    let shared = p.with_account(&account, 1).await;
    let free = p.without_account(FAKE_NO_SIGN_IN, 2, "").await;
    p.t.run_secs(1).await;
    for one in [&shared, &free] {
        let before = stored(&account, one.device).await;
        let to = of_meter(one.device);
        p.api_save(&to, CHANGED).await.assert_status(422);
        p.save(&to, CHANGED)
            .await
            .assert_redirect_to(p.path("meters"));
        assert_eq!(stored(&account, one.device).await, before);
    }
    p.t.stop().await;
}

/// The addresses that Status and the warning above every page lead to, for this meter.
async fn ways_out(p: &Page<'_>, of: &Several) -> (Vec<Value>, Vec<Value>) {
    let page = p.get(&p.path("status")).await.assert_inertia();
    let machines = page.prop("machines").unwrap().as_array().unwrap();
    let on = |m: &&Value| of.machines.iter().any(|id| m["id"] == json!(id));
    let next = |m: &Value| m["status"]["next"]["href"].clone();
    let banners = page.prop("banners").unwrap().as_array().unwrap();
    let refused = banners.iter().filter(|b| b["kind"] == "needs_password");
    (
        machines.iter().filter(on).map(next).collect(),
        refused.map(|b| b["href"].clone()).collect(),
    )
}

#[laravel::test]
async fn f022_as2_7_way_out_leads_to_the_field_for_the_password(app: Application) {
    let p = Page::new(&app).await;
    let account = p.account(TAPO_USERNAME).await;
    let shared = p.with_account(&account, 1).await;
    let own = p.without_account(FAKE_TWO_CHANNELS, 2, OWN_PASSWORD).await;
    let open = p.without_account(FAKE_OWN_PASSWORD, 3, "").await;
    p.t.run_secs(2).await;
    assert_eq!(p.row(open.device).await["open"], true);

    // Two are changed in the maker's app, and the open one gets its first.
    for one in [&shared, &own, &open] {
        one.meter.set(|m| m.password = CHANGED.into());
    }
    p.t.run_secs(15).await;
    for (one, to) in [
        (&shared, of_account(&account)),
        (&own, of_meter(own.device)),
        (&open, of_meter(open.device)),
    ] {
        let field = json!(p.way_out(one.device));
        let (next, banners) = ways_out(&p, one).await;
        assert_eq!(next, vec![field.clone(); one.machines.len()]);
        assert!(banners.contains(&field), "{banners:?}");
        let row = p.row(one.device).await;
        assert_eq!(row["password_needed"], true);
        assert_eq!(row["open"], false);

        p.save(&to, CHANGED).await;
        p.t.run_secs(2).await;
        let (next, banners) = ways_out(&p, one).await;
        assert_eq!(next, vec![Value::Null; one.machines.len()]);
        assert!(!banners.contains(&field), "{banners:?}");
    }
    p.t.stop().await;
}

#[laravel::test]
async fn f022_as2_8_one_account_is_one_warning(app: Application) {
    let p = Page::new(&app).await;
    let account = p.account(TAPO_USERNAME).await;
    let mut meters = Vec::new();
    for n in 1..=3 {
        meters.push(p.with_account(&account, n).await);
    }
    for n in 4..=5 {
        meters.push(p.without_account(FAKE_OWN_PASSWORD, n, OWN_PASSWORD).await);
    }
    for one in &meters {
        one.meter.set(|m| m.password = CHANGED.into());
    }
    p.t.run_secs(15).await;

    let (_, banners) = ways_out(&p, &meters[0]).await;
    let fields: Vec<Value> = meters.iter().map(|m| json!(p.way_out(m.device))).collect();
    let leading_to = |to: &[Value]| banners.iter().filter(|b| to.contains(b)).count();
    assert_eq!(banners.len(), 3, "{banners:?}");
    assert_eq!(leading_to(&fields[..3]), 1, "one for the account");
    assert_eq!(leading_to(&fields[3..]), 2, "one for each own password");
    p.t.stop().await;
}
