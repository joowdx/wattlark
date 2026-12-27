//! How the shop came to have some of everything, through what the owner and the tablets do.

use app::actions::catalogue_items::{self, ItemChanges, NewItem};
use app::actions::item_asks::AskedChanges;
use app::actions::payment_codes::NewCode;
use app::actions::payment_methods::{self, MethodChanges, NewMethod};
use app::actions::sales::NewLine;
use app::actions::stock::{self, NewStock, NewStockLine, Submission};
use app::actions::{Made, enrolments, payment_undos, phones, received_payments, void_decisions};
use app::models::{
    Account, ApplianceProfile, CatalogueItem, Event, EventKind, Fitting, ItemKind, Machine,
    MachineKind, Meter, Outcome, PaymentMethod, PaymentUndoRequest, Phone, PhoneRecord,
    PhoneStretch, Sale, Shift, Shop, User, VoidRequest, WriteOffReason,
};
use app::services::{Secret, SecretBox};
use app::support::fake::channel_of;
use app::support::{Money, now_ms};
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde_json::{Value, json};

use super::rebuild::codes::{BUSINESS, example};
use super::rebuild::tablet::f013::f010::f003::ledger::{audit_catalogue, audit_stock};
use super::rebuild::tablet::f013::f010::{Kit, PHONE_TOKEN};
use super::rebuild::tablet::f013::{
    MINUTE, Signed, by_gcash, closing, contact, hour_of_two, key, opening, outcomes,
    owner_sells_line, sachets, stock_in, void_of,
};
use super::rebuild::tablet::{because, laundry, marks, paid, put_in, unpaid};
use super::rebuild::{Computer, Files, count, files, photos, run};

/// The token of a tablet that the owner removed while records waited on it.
pub const LOST_TOKEN: &str = "lost-token-0123456789abcdefghijklmnopqrstuvw";
pub const ACCOUNT_PASSWORD: &str = "the meters' password";

/// It has no package (018), no service to take photos for (021), and no add-ons (024), so nothing
/// to mark by itself (028).
const NOT_SOLD: [&str; 7] = [
    "sale_add_ons",
    "order_additions",
    "sale_line_parts",
    "service_photos",
    "service_photo_changes",
    "service_photo_files",
    "entry_things",
];

pub async fn build() -> Files {
    let computer = Computer::new();
    let app = computer.app();
    let happened = async || {
        ApplianceProfile::sync(&[OLD_PROFILE]).await.unwrap();
        ApplianceProfile::sync_shipped().await.unwrap();
        // The hour of the fixture and an hour since, so that all of it is past by now.
        app.travel_to(laravel::now().checked_sub(2.hours()).unwrap());
        let (kit, ana, _, from) = hour_of_two(&app, "ben").await;
        audit_catalogue(&kit.pos.owner, &kit.pos.shop).await;
        audit_stock(&kit.pos.owner, &kit.pos.shop).await;
        set_up(&kit).await;
        sell(&app, &kit, &ana, from).await;
        decide(&app, &kit).await;
        devices(&app, &kit, &ana).await;
        now_ms()
    };
    let at = app.scope(happened).await;
    drop(app);
    run(&computer.database(), &machines_ran(at)).await;
    // The server starts on it, which makes the certificate and checks the whole history.
    computer.start(0).await.stop().await;
    for table in app::actions::rebuild::carried::LEFT_OUT {
        let rows = count(&computer.database(), table).await;
        assert!(
            rows > 0 || NOT_SOLD.contains(table),
            "the shop has nothing in {table}"
        );
    }
    run(&computer.database(), "PRAGMA wal_checkpoint(TRUNCATE);").await;
    files(computer.data())
}

/// A profile that the program does not ship any more.
const OLD_PROFILE: &str = r#"{ "key": "old-dryer", "version": 1, "kind": "dryer",
    "name": "Old dryer", "validated": true, "standby_w": 12, "abandon_quiet_ms": 600000,
    "run_w": 150, "off_w": 20, "off_confirm_ms": 3000, "run_min_readings": 3 }"#;

async fn set_up(kit: &Kit) {
    let (owner, now) = (kit.pos.owner.id, now_ms());
    machines(kit, now).await;
    other_shop(&kit.pos.owner, &kit.pos.other_shop).await;
    let item = async |item: &CatalogueItem, changes| {
        let done = catalogue_items::update(owner, item, changes, now).await;
        done.unwrap();
    };
    let dearer = ItemChanges {
        price: Some(Money(6_500)),
        ..Default::default()
    };
    item(&kit.pos.wash, dearer).await;
    let retired = ItemChanges {
        active: Some(false),
        ..Default::default()
    };
    item(
        &product(&kit.pos.owner, &kit.pos.shop, "Softener", 7).await,
        retired,
    )
    .await;

    let maya = NewCode::new(example(BUSINESS).content, Some("Made Up Laundry"));
    method(kit, "Maya", Some(maya), None).await;
    let bank = method(kit, "Bank", None, Some("0012345678")).await;
    let renamed = MethodChanges {
        name: Some("BPI".to_owned()),
        ..Default::default()
    };
    let done = payment_methods::update(owner, &bank, renamed, now + 1).await;
    done.unwrap();
    let mistake = method(kit, "Mistake", None, Some("0099999999")).await;
    let done = payment_methods::delete(owner, &mistake, now + 1).await;
    done.unwrap();
}

async fn other_shop(owner: &User, shop: &Shop) {
    product(owner, shop, "Starch", 4).await;
    Machine::factory()
        .recycle(shop)
        .state(|m, _| m.name("Washer 9"))
        .create()
        .await
        .unwrap();
}

/// Washer 1 on its second meter, Dryer 1 on one the owner disabled twice, Dryer 2 on an old profile,
/// and a meter that is on no machine.
async fn machines(kit: &Kit, now: i64) {
    let shop = &kit.pos.shop;
    // The one maker whose accounts a shop of before 022 knew.
    let account = Account::factory().recycle(shop).create();
    let account = account.vendor("tplink").await.unwrap();
    let secrets = laravel::resolve::<SecretBox>().await.unwrap();
    let sealed = secrets.seal(account.id, &Secret::new(ACCOUNT_PASSWORD.to_owned()));
    update!(Account::query().filter(Account::id.eq(account.id)) {
        password_ct: sealed.ciphertext,
        password_nonce: sealed.nonce.to_vec(),
    })
    .await
    .unwrap();
    let old = ApplianceProfile::shipped_id("old-dryer", 1);
    let dryer2 = Machine::factory()
        .recycle(shop)
        .state(move |m, _| {
            m.name("Dryer 2")
                .kind(MachineKind::Dryer)
                .profile_id(old)
                .active(false)
        })
        .create()
        .await
        .unwrap();
    let hour_ago = now - 60 * MINUTE;
    let twice = [hour_ago + 5 * MINUTE, hour_ago + 10 * MINUTE];
    for (machine, from_ms, to_ms, disabled) in [
        (
            Some(&kit.pos.washer),
            hour_ago,
            Some(hour_ago + MINUTE),
            &[][..],
        ),
        (Some(&kit.pos.washer), hour_ago + MINUTE, None, &[]),
        (Some(&kit.pos.dryer), hour_ago, None, &twice),
        (Some(&dryer2), hour_ago, None, &[]),
        (None, 0, None, &twice[1..]),
    ] {
        let meter = Meter::factory()
            .with_channels(1)
            .recycle(shop)
            .recycle(&account);
        let enabled = disabled.is_empty();
        let meter = meter.state(move |p, _| p.enabled(enabled));
        let meter = meter.create().await.unwrap();
        for at in disabled {
            create!(Event {
                shop_id: shop.id,
                meter_id: Some(meter.id),
                machine_id: machine.map(|m| m.id),
                kind: EventKind::MeterDisabled,
                started_ms: *at,
                ended_ms: Some(*at),
                detail: "disabled by the owner".to_owned(),
                actor_user_id: Some(kit.pos.owner.id),
            })
            .await
            .unwrap();
        }
        if let Some(machine) = machine {
            create!(Fitting {
                shop_id: shop.id,
                machine_id: machine.id,
                channel_id: channel_of(meter.id, 1),
                from_ms,
                to_ms,
            })
            .await
            .unwrap();
        }
    }
}

async fn product(owner: &User, shop: &Shop, name: &str, opening: i64) -> CatalogueItem {
    let new = NewItem {
        name: name.to_owned(),
        kind: ItemKind::Product,
        price: Some(Money(1_000)),
        unit: Some("sachet".to_owned()),
        opening: Some(opening),
        low_stock: Some(5),
        icon: None,
        colour: None,
        asked: AskedChanges::default(),
        way: Default::default(),
        add_ons: None,
        uses: None,
        parts: None,
        left_out: None,
        pack: None,
    };
    catalogue_items::create(owner.id, shop.id, new, now_ms())
        .await
        .unwrap()
}

async fn method(
    kit: &Kit,
    name: &str,
    code: Option<NewCode>,
    number: Option<&str>,
) -> PaymentMethod {
    let new = NewMethod {
        name: name.to_owned(),
        asks_reference: true,
        number: number.map(str::to_owned),
        code,
    };
    let version = payment_methods::create(kit.pos.owner.id, kit.pos.shop.id, new, now_ms())
        .await
        .unwrap();
    PaymentMethod::find_or_fail(version.method_id)
        .await
        .unwrap()
}

/// Two shifts of ana on the tablet, the second still open. Record 15 never arrives. Of the five
/// orders one is released and one is voided before anything was done to it.
async fn sell(app: &Application, kit: &Kit, ana: &Signed, from: i64) {
    let photo = photos::photo(1);
    let at = |seq: i64| from + seq * MINUTE;
    let record = |seq, kind, data| ana.record(seq, kind, at(seq), data);
    let named = |mut record: Value, name: &str| {
        record["name"] = json!(name);
        record
    };
    let gcash = |number| {
        let mut sale = laundry(kit, 11, number, 1, 0);
        by_gcash(kit, &mut sale, "998877665544");
        sale
    };
    let mut with_photo = photos::read_from(kit, &kit.pos.gcash, &photo);
    with_photo["photo"]["receipt"] = json!({ "account": "09*****0142" });
    let wash = put_in("washer", 1, kit.pos.washer.id);
    let undo = json!({ "payment": { "key": key(6) }, "reason": "Wrong order" });
    let released = because("released", "In a hurry");
    let back = json!({ "step": "undo", "undoes": { "key": key(18) }, "reason": "Wrong order" });
    let sent = [
        record(1, "shift_open", opening()),
        named(record(2, "sale", laundry(kit, 1, 1, 1, 1)), "Mrs. Reyes"),
        record(3, "queue", marks(2, &[wash])),
        record(4, "sale", with_photo),
        record(5, "sale", unpaid(kit, 1, 2)),
        record(6, "payment", paid(5, 1)),
        record(7, "payment_undo", undo),
        record(8, "void_request", void_of(4)),
        record(9, "stock", stock_in(kit)),
        record(10, "shift_close", closing(1)),
        record(11, "shift_open", opening()),
        record(12, "sale", gcash(3)),
        named(record(13, "sale", gcash(4)), "Mr. Cruz"),
        record(14, "sale", gcash(5)),
        record(16, "sale", sachets(kit, 11)),
        record(17, "queue", marks(12, std::slice::from_ref(&released))),
        record(18, "queue", marks(5, &[released])),
        record(19, "queue", marks(5, &[back])),
        record(20, "sale", laundry(kit, 11, 6, 1, 0)),
        record(21, "void_request", void_of(20)),
    ];
    let mut expected = ["stored"; 20];
    expected[12] = "reference_used";
    expected[13] = "reference_used";
    assert_eq!(outcomes(app, &sent).await, expected);
    let delivered = photos::deliver(app, PHONE_TOKEN, 4, &photo).await;
    delivered.assert_successful();
    look_at_payment(kit).await;
}

/// The owner ticks the payment whose receipt was read (026).
async fn look_at_payment(kit: &Kit) {
    let photographed = Sale::query().filter(Sale::photo_sha256.is_not_null());
    let sale = photographed.sole().await.unwrap();
    let ticked = received_payments::record(&kit.pos.owner, sale.id, true, now_ms());
    ticked.await.unwrap();
}

/// The owner answers all but one of what waits, and sells more bleach than there is.
async fn decide(app: &Application, kit: &Kit) {
    let (owner, now) = (&kit.pos.owner, now_ms());
    for void in VoidRequest::query().get().await.unwrap() {
        void_decisions::decide(owner, &void, Outcome::Approve, None, now)
            .await
            .unwrap();
    }
    let undo = PaymentUndoRequest::query().first_or_fail().await.unwrap();
    payment_undos::decide(owner, &undo, Outcome::Reject, None, now)
        .await
        .unwrap();
    let held = PhoneRecord::query().filter(PhoneRecord::record_key.eq(key(14)));
    let held = held.first_or_fail().await.unwrap();
    app.post(format!("/held/{}/decision", held.id))
        .acting_as(owner)
        .form([("outcome", "refuse"), ("reason", "Sold twice")])
        .await
        .assert_redirect();
    let bleach = product(owner, &kit.pos.shop, "Bleach", 3).await.id;
    let all_of_it = NewLine {
        item_id: bleach,
        quantity: 3,
        shown_minor: 1_000,
        parts: Vec::new(),
        asked: None,
        taken: Default::default(),
        add_ons: Vec::new(),
    };
    let open = Shift::open_in(kit.pos.shop.id).await.unwrap();
    owner_sells_line(kit, open.as_ref(), all_of_it).await;
    let spilled = NewStock {
        submit_key: "spilled-bleach-0001".to_owned(),
        kind: Submission::WriteOff,
        lines: vec![NewStockLine {
            item_id: bleach,
            quantity: Some(2),
            counted: None,
            reason: Some(WriteOffReason::Damaged),
            note: None,
        }],
    };
    stock::record(owner, &kit.pos.shop, spilled, None, &Made::at(now))
        .await
        .unwrap();
}

/// The tablets say how they stand, one is removed, and a new one has a code but did not use it.
async fn devices(app: &Application, kit: &Kit, ana: &Signed) {
    let (owner, shop, now) = (kit.pos.owner.id, &kit.pos.shop, now_ms());
    contact(app, true, 0, Some(ana.sign_in)).await.assert_ok();
    PhoneStretch::factory()
        .recycle(shop)
        .recycle(&kit.phone)
        .create()
        .await
        .unwrap();
    let lost = Phone::factory()
        .recycle(shop)
        .recycle(&kit.pos.owner)
        .token(LOST_TOKEN)
        .state(|p, _| p.name("Lost tablet").waiting(2))
        .create()
        .await
        .unwrap();
    phones::revoke(owner, &lost, now).await.unwrap();
    enrolments::create(owner, shop.id, "New tablet", now)
        .await
        .unwrap();
}

/// What the server writes down while meters are read and pages are open.
fn machines_ran(at: i64) -> String {
    let minute = at - at % MINUTE;
    let (start, end) = (at - 30 * MINUTE, at - MINUTE);
    format!(
        "CREATE TEMP TABLE ran AS
           SELECT m.id AS machine, m.shop_id AS shop, m.profile_id AS profile, f.channel_id AS channel, c.meter_id AS meter
           FROM machines m JOIN machine_channels f ON f.machine_id = m.id AND f.to_ms IS NULL
             JOIN meter_channels c ON c.id = f.channel_id
           WHERE m.name = 'Washer 1';
         INSERT INTO readings SELECT channel, {at}, shop, machine, 300, 230, 1.4, 1 FROM ran;
         INSERT INTO readings_minute
           SELECT channel, {minute}, shop, machine, 30, 300, 290, 310, 230, 1.4, 5, 0 FROM ran;
         INSERT INTO events (id, shop_id, meter_id, machine_id, kind, cause, started_ms, ended_ms)
           SELECT 'a-gap', shop, meter, machine, 'gap', 'meter_unreachable', {start}, {end} FROM ran;
         INSERT INTO cycles (id, shop_id, machine_id, channel_id, profile_id, started_ms, ended_ms,
                             status, spans_gap, profile_not_validated, energy_wh, peak_w, created_ms)
           SELECT 'a-cycle', shop, machine, channel, profile, {start}, {end}, 'complete', 1, 0, 100,
                  300, {start} FROM ran;
         INSERT INTO cycle_gaps VALUES ('a-cycle', 'a-gap');
         INSERT INTO unrecognised_activity
           SELECT 'a-bump', shop, machine, channel, profile, {start}, {end}, 1, 20, {start} FROM ran;
         INSERT INTO server_runs VALUES ('01a2aa56-0000-7000-8000-000000000001', {start}, {end}, '1');
         INSERT INTO sessions VALUES ('a-session', NULL, NULL, NULL, '', {at});
         INSERT INTO cache VALUES ('a-key', '1', {at});
         INSERT INTO cache_locks VALUES ('a-lock', 'someone', {at});
         DROP TABLE ran;"
    )
}
