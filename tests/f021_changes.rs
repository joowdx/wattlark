//! 021 US4: the photos of an order change until the work on them starts (R22 to R24).

use crate::f014_examples;
use crate::f021_common;

use std::collections::HashMap;

use app::actions::Made;
use app::actions::catalogue_items::ItemChanges;
use app::actions::item_asks::AskedChanges;
use app::actions::void_requests;
use app::models::{
    Asks, AuditEntry, MachineKind, PhotoChange, QueueEntry, QueueStep, Sale, ServicePhoto,
    ServicePhotoChange,
};
use app::services::{AuditGate, photo_drafts};
use f014_examples::{Examples, PhotoExample};
use f021_common::f018::f014::f010::f003::last_sale;
use f021_common::f018::f014::f010::f003::ledger::{audit_catalogue, audit_stock};
use f021_common::f018::f014::f010::record;
use f021_common::f018::f014::f013::only;
use f021_common::f018::f014::f013::{SECOND_TOKEN, ask_from, second_tablet, send_from, sign_in_on};
use f021_common::f018::f014::*;
use f021_common::f018::{change, holds, line};
use f021_common::photos::light_photo;
use f021_common::shoes::{Shoes, shoes};
use f021_common::{asking, fingerprint, with_photos, with_photos_of};
use laravel::inertia::AssertablePage;
use laravel::model::create;
use laravel::storage;
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const ONE: &[u8] = b"one";
const TWO: &[u8] = b"two";
const THREE: &[u8] = b"three";

/// What a line of an example is of: its photos lock apart (021 AS4-15).
#[derive(Clone, Copy)]
enum OrderPart {
    Laundry,
    Services,
}

/// Ana's shift with order 1 of record 2: Shoe cleaning that is tracked.
struct Sold {
    f: Shoes,
}

impl Sold {
    /// One Shoe cleaning that asked for photos as said, sold with `photos`.
    async fn with(app: &Application, asks: &str, photos: &[&[u8]]) -> Self {
        let photos: Vec<_> = photos.iter().map(|photo| (*photo, 1_000)).collect();
        Self::lines(app, |f| vec![with_photos(cleaning(f, 1, asks), &photos)]).await
    }

    async fn lines(app: &Application, lines: impl Fn(&Shoes) -> Vec<Value>) -> Self {
        let f = shoes(app).await;
        audit_catalogue(&f.kit.pos.owner, &f.kit.pos.shop).await;
        audit_stock(&f.kit.pos.owner, &f.kit.pos.shop).await;
        let mut sale = f.sale(2, &lines(&f), None);
        sale["data"]["order_number"] = json!(1);
        assert_eq!(outcomes(app, &[sale]).await, ["stored"]);
        Self { f }
    }

    fn at(&self, seq: i64) -> i64 {
        self.f.from + seq * MINUTE
    }

    /// Sends `data` as record `seq`, made `seq` minutes after the shift began: what became of it.
    async fn later(&self, app: &Application, seq: i64, data: Value) -> String {
        let record = self.f.ana.record(seq, "photos", self.at(seq), data);
        outcomes(app, &[record]).await.remove(0)
    }

    /// Record `seq`, `steps` marked `minute` minutes after the shift began.
    async fn marked(&self, app: &Application, seq: i64, minute: i64, steps: &[Value]) {
        let record = self
            .f
            .ana
            .record(seq, "queue", self.at(minute), marks(2, steps));
        assert_eq!(outcomes(app, &[record]).await, ["stored"]);
    }

    /// Ben starts it on the other tablet, `minute` minutes after the shift began.
    async fn started_by_ben(&self, app: &Application, minute: i64) {
        second_tablet(&self.f.kit).await;
        let ben = sign_in_on(app, SECOND_TOKEN, "ben").await;
        let id = order(1).await.order.id;
        let steps = json!({ "order": { "id": id }, "steps": [step("started")] });
        let mut record = ben.record(1_001, "queue", self.at(minute), steps);
        // Ben signed in later than that by the server's clock.
        record["time_certain"] = json!(false);
        let answer = send_from(app, SECOND_TOKEN, &[record]).await;
        only(&answer, "stored");
    }

    async fn now(&self, app: &Application, data: Value) -> Value {
        stored(app, &self.f.ana.token, "photos", data).await
    }

    async fn refused(&self, app: &Application, data: Value, code: &str) -> Value {
        refused(app, &self.f.ana.token, "photos", data, code).await
    }
}

fn cleaning(f: &Shoes, quantity: i64, asks: &str) -> Value {
    let line = line(&f.sells.shoes, quantity, 25_000, &[]);
    asking(line, asks, "no", true)
}

/// A change of the first single item of line 1 of the order of record 2.
fn changing(removes: Option<&[u8]>, adds: Option<&[u8]>) -> Value {
    let mut data = json!({ "order": { "key": key(2) }, "line": 1, "piece": 1 });
    if let Some(photo) = removes {
        data["removes"] = json!(fingerprint(photo));
    }
    if let Some(photo) = adds {
        data["adds"] = json!({ "sha256": fingerprint(photo), "before_ms": 3_000 });
    }
    data
}

fn of(mut data: Value, line: i64, part: Option<i64>, piece: i64) -> Value {
    data["line"] = json!(line);
    data["part"] = json!(part);
    data["piece"] = json!(piece);
    data
}

fn undo(seq: i64) -> Value {
    json!({ "step": "undo", "undoes": { "key": key(seq) } })
}

/// The photos that stand, as piece, place and picture.
async fn standing() -> Vec<(i64, i64, String)> {
    let photos = ServicePhoto::query()
        .filter(ServicePhoto::stands())
        .order_by(ServicePhoto::piece)
        .order_by(ServicePhoto::position);
    let photos = photos.get().await.unwrap();
    let row = |p: ServicePhoto| (p.piece, p.position, p.sha256);
    photos.into_iter().map(row).collect()
}

fn at_first(photos: &[&[u8]]) -> Vec<(i64, i64, String)> {
    let row = |(at, photo): (usize, &&[u8])| (1, at as i64 + 1, fingerprint(photo));
    photos.iter().enumerate().map(row).collect()
}

async fn changes() -> Vec<ServicePhotoChange> {
    let changes = ServicePhotoChange::query().order_by(ServicePhotoChange::ts_ms);
    changes.get().await.unwrap()
}

/// The photos of the first item in the order of an answer.
fn shown(order: &Value) -> Vec<&str> {
    let photos = order["items"][0]["photos"].as_array().unwrap();
    photos
        .iter()
        .map(|p| p["sha256"].as_str().unwrap())
        .collect()
}

#[laravel::test]
async fn f021_as4_13_a_photo_is_added_replaced_and_removed(app: Application) {
    let t = Sold::with(&app, "optional", &[ONE, TWO]).await;
    let sale = last_sale().await;

    let order = t.now(&app, changing(None, Some(THREE))).await;
    assert_eq!(order["number"], 1);
    assert_eq!(
        shown(&order),
        [ONE, TWO, THREE].map(fingerprint),
        "added at the end"
    );

    let order = t.now(&app, changing(Some(ONE), Some(b"new one"))).await;
    let now = [b"new one".as_slice(), TWO, THREE];
    assert_eq!(shown(&order), now.map(fingerprint), "in the same place");

    let order = t.now(&app, changing(Some(TWO), None)).await;
    assert_eq!(shown(&order), [b"new one", THREE].map(fingerprint));

    t.now(&app, changing(None, Some(TWO))).await;
    assert_eq!(standing().await, at_first(&now), "the free place");

    let kinds: Vec<_> = changes().await.into_iter().map(|c| c.change).collect();
    let (added, replaced, removed) = (
        PhotoChange::Added,
        PhotoChange::Replaced,
        PhotoChange::Removed,
    );
    assert_eq!(kinds, [added, replaced, removed, added]);
    let photos = ServicePhoto::query().count().await.unwrap();
    assert_eq!(photos, 5, "none is deleted");
    let unchanged = Sale::find_or_fail(sale.id).await.unwrap();
    assert_eq!(unchanged.total_minor, sale.total_minor);
    assert_history_agrees().await;
}

#[laravel::test]
async fn f021_as4_13_a_change_keeps_who_when_and_when_it_was_taken(app: Application) {
    let t = Sold::with(&app, "optional", &[ONE]).await;
    let outcome = t.later(&app, 3, changing(Some(ONE), Some(TWO))).await;
    assert_eq!(outcome, "stored");
    let change = changes().await.remove(0);
    let old = ServicePhoto::query().filter(ServicePhoto::change_id.is_null());
    let old = old.first_or_fail().await.unwrap();
    assert_eq!(change.user_id, t.f.ana.user);
    assert_eq!(change.ts_ms, t.at(3));
    assert_eq!(change.submit_key, key(3));
    assert_eq!(change.removed_photo_id, Some(old.id));
    let new = ServicePhoto::query().filter(ServicePhoto::change_id.eq(change.id));
    let new = new.first_or_fail().await.unwrap();
    assert_eq!(new.taken_ms, t.at(3) - 3_000);
    assert_eq!((new.piece, new.position), (1, 1));
}

#[laravel::test]
async fn f021_as4_13_by_an_attendant_who_did_not_sell_it_and_has_no_shift(app: Application) {
    let t = Sold::with(&app, "required", &[ONE]).await;
    second_tablet(&t.f.kit).await;
    let ben = sign_in_on(&app, SECOND_TOKEN, "ben").await;
    let mut data = changing(None, Some(TWO));
    data["order"] = json!({ "id": order(1).await.order.id });
    let record = ben.record(1_001, "photos", app::support::now_ms(), data);
    let answer = ask_from(&app, SECOND_TOKEN, &ben.token, &record).await;
    let order = only(&answer, "stored");
    assert_eq!(shown(&order), [ONE, TWO].map(fingerprint));
    assert_eq!(changes().await[0].user_id, ben.user);
}

#[laravel::test]
async fn f021_as4_13_each_single_item_and_part_has_its_own_photos(app: Application) {
    let t = Sold::lines(&app, |f| {
        let part = asking(holds(&f.sells.shoes, 1), "optional", "no", true);
        let parts = [part, holds(&f.kit.pos.detergent, 1)];
        let two = with_photos_of(cleaning(f, 2, "optional"), 2, &[(ONE, 0)]);
        vec![two, line(&f.sells.package, 1, 30_000, &parts)]
    })
    .await;
    t.now(&app, changing(None, Some(ONE))).await;
    let of_two = of(changing(Some(ONE), Some(TWO)), 1, None, 2);
    t.now(&app, of_two).await;
    let of_part = of(changing(None, Some(THREE)), 2, Some(1), 1);
    t.now(&app, of_part).await;
    let photos = ServicePhoto::query().filter(ServicePhoto::stands());
    let photos = photos.get().await.unwrap();
    let of_part = |p: &&ServicePhoto| p.sale_part_id.is_some();
    let part: Vec<_> = photos.iter().filter(of_part).collect();
    assert_eq!(part.len(), 1);
    assert_eq!(part[0].sha256, fingerprint(THREE));
    let of_line = photos.iter().filter(|p| p.sale_part_id.is_none());
    let mut of_line: Vec<_> = of_line.map(|p| (p.piece, p.sha256.clone())).collect();
    of_line.sort();
    assert_eq!(of_line, [(1, fingerprint(ONE)), (2, fingerprint(TWO))]);
    assert_history_agrees().await;
}

#[laravel::test]
async fn f021_as4_14_the_last_photo_of_a_required_one_is_only_replaced(app: Application) {
    let t = Sold::with(&app, "required", &[ONE, TWO]).await;
    t.now(&app, changing(Some(ONE), None)).await;
    t.refused(&app, changing(Some(TWO), None), "photo_needed")
        .await;
    t.now(&app, changing(Some(TWO), Some(THREE))).await;
    let photos = standing().await;
    assert_eq!(photos, [(1, 2, fingerprint(THREE))]);
}

#[laravel::test]
async fn f021_as4_14_what_counts_is_what_the_sale_asked(app: Application) {
    let t = Sold::with(&app, "required", &[ONE]).await;
    let shoes = &t.f.sells.shoes;
    let photo = Some(Asks::No);
    let asked = AskedChanges {
        photo,
        ..AskedChanges::default()
    };
    let changes = ItemChanges {
        asked,
        ..ItemChanges::default()
    };
    change(&t.f.kit, shoes, changes).await;
    assert_eq!(
        t.later(&app, 3, changing(Some(ONE), None)).await,
        "cannot_store"
    );
    t.refused(&app, changing(Some(ONE), None), "photo_needed")
        .await;
    assert_eq!(standing().await, at_first(&[ONE]));
}

#[laravel::test]
async fn f021_as4_15_after_the_start_a_change_is_refused(app: Application) {
    let t = Sold::with(&app, "optional", &[ONE]).await;
    t.marked(&app, 3, 3, &[step("started")]).await;
    for data in [
        changing(None, Some(TWO)),
        changing(Some(ONE), Some(TWO)),
        changing(Some(ONE), None),
    ] {
        t.refused(&app, data, "photos_locked").await;
    }
    t.marked(&app, 4, 4, &[undo(3)]).await;
    t.now(&app, changing(None, Some(TWO))).await;
    assert_eq!(standing().await, at_first(&[ONE, TWO]));
}

#[laravel::test]
async fn f021_as4_15_a_service_that_is_not_tracked_never_changes(app: Application) {
    let t = Sold::lines(&app, |f| {
        let ironing = line(&f.sells.ironing, 1, 5_000, &[]);
        vec![
            asking(ironing, "optional", "no", false),
            cleaning(f, 1, "no"),
        ]
    })
    .await;
    t.refused(&app, changing(None, Some(ONE)), "photos_locked")
        .await;
}

#[laravel::test]
async fn f021_as4_15_a_voided_order_never_changes(app: Application) {
    let t = Sold::with(&app, "optional", &[]).await;
    let (owner, sale) = (&t.f.kit.pos.owner, last_sale().await);
    void_requests::request(owner, &sale, "Wrong item", None, &Made::now())
        .await
        .unwrap();
    t.refused(&app, changing(None, Some(ONE)), "photos_locked")
        .await;
    assert_eq!(
        t.later(&app, 4, changing(None, Some(ONE))).await,
        "stored",
        "made before the void"
    );
}

fn examples() -> Examples {
    serde_json::from_str(include_str!("fixtures/queue_orders.json")).unwrap()
}

/// The entries of `example`, straight in the database: they need not be possible one by one.
async fn marked_as(kit: &Kit, ana: Uuid, order: Uuid, example: &PhotoExample, base: i64) {
    let mut made: HashMap<i64, Uuid> = HashMap::new();
    for entry in example.entries.as_array().unwrap() {
        let text = |field: &str| entry[field].as_str().map(str::to_owned);
        let run = &entry["run"];
        let kind = (!run.is_null()).then(|| match run["kind"].as_str() {
            Some("washer") => MachineKind::Washer,
            _ => MachineKind::Dryer,
        });
        let machine = kind.map(|kind| match kind {
            MachineKind::Washer => kit.pos.washer.id,
            MachineKind::Dryer => kit.pos.dryer.id,
        });
        let step: QueueStep = serde_json::from_value(entry["step"].clone()).unwrap();
        let submission = text("submission").unwrap();
        let row = create!(QueueEntry {
            shop_id: kit.pos.shop.id,
            order_id: order,
            step,
            run_kind: kind,
            run_no: run["no"].as_i64(),
            machine_id: machine.filter(|_| !entry["machine"].is_null()),
            running: None,
            others: None,
            reason: text("reason"),
            undoes_id: entry["undoes"].as_i64().map(|id| made[&id]),
            user_id: ana,
            ts_ms: base + entry["ts_ms"].as_i64().unwrap(),
            arrived_ms: base + entry["arrived_ms"].as_i64().unwrap(),
            time_certain: true,
            phone_id: None,
            submit_key: format!("{order}-{submission}"),
            position: entry["position"].as_i64().unwrap() + 1,
            queue_id: None,
            from_step_id: None,
            to_step_id: None,
            step_name: None,
        })
        .await
        .unwrap();
        made.insert(entry["id"].as_i64().unwrap(), row.id);
    }
}

/// The lines of `example`, each asking for photos, with the part that each is of.
fn lines_of(f: &Shoes, example: &PhotoExample) -> Vec<(Value, OrderPart)> {
    let pos = &f.kit.pos;
    let asks = |line: Value| asking(line, "optional", "no", false);
    let mut lines = Vec::new();
    if example.washes > 0 {
        let wash = line(&pos.wash, example.washes, 6_000, &[]);
        lines.push((asks(wash), OrderPart::Laundry));
    }
    if example.dries > 0 {
        let dry = line(&pos.dry, example.dries, 5_000, &[]);
        lines.push((asks(dry), OrderPart::Laundry));
    }
    if example.things != json!([]) {
        lines.push((cleaning(f, 1, "optional"), OrderPart::Services));
    }
    lines
}

#[laravel::test]
async fn f021_sc011_every_case_of_the_steps_is_done_or_refused(app: Application) {
    let f = shoes(&app).await;
    let (mut seq, mut wrong) = (2, Vec::new());
    let mut photos = examples().photos;
    // Those over single items are of 028.
    photos.retain(|example| !example.what.starts_with("queues: "));
    for (at, example) in photos.iter().enumerate() {
        // A record is never from before the one that the tablet made before it.
        let base = f.from + (at as i64 + 1) * MINUTE / 2;
        let (number, sale) = (at as i64 + 1, seq);
        let lines = lines_of(&f, example);
        let rows: Vec<_> = lines.iter().map(|(line, _)| line.clone()).collect();
        let mut record = f.sale(sale, &rows, None);
        record["made_ms"] = json!(base + example.sold_ms);
        record["data"]["order_number"] = json!(number);
        assert_eq!(
            outcomes(&app, &[record]).await,
            ["stored"],
            "{}",
            example.what
        );
        marked_as(
            &f.kit,
            f.ana.user,
            order(number).await.order.id,
            example,
            base,
        )
        .await;

        let mut records = Vec::new();
        let mut expected = Vec::new();
        for shown in &example.at {
            for (no, (_, part)) in lines.iter().enumerate() {
                seq += 1;
                let photo = format!("photo {seq}");
                let mut data = of(
                    changing(None, Some(photo.as_bytes())),
                    no as i64 + 1,
                    None,
                    1,
                );
                data["order"] = json!({ "key": key(sale) });
                records.push(f.ana.record(seq, "photos", base + shown.ms, data));
                let open = match part {
                    OrderPart::Laundry => shown.laundry,
                    OrderPart::Services => shown.open != json!([]),
                };
                expected.push(if open { "stored" } else { "cannot_store" });
            }
        }
        let became = outcomes(&app, &records).await;
        if became != expected {
            wrong.push(format!("{}: {became:?}, not {expected:?}", example.what));
        }
        seq += 1;
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[laravel::test]
async fn f021_as4_16_a_change_made_in_time_is_done_when_it_arrives(app: Application) {
    let t = Sold::with(&app, "optional", &[ONE]).await;
    t.started_by_ben(&app, 10).await;
    assert_eq!(
        t.later(&app, 5, changing(None, Some(TWO))).await,
        "stored",
        "the work started at 10"
    );
    assert_eq!(standing().await, at_first(&[ONE, TWO]));
}

/// The work started before the change of record 11 was made, which is now held.
async fn too_late(app: &Application) -> Sold {
    let t = Sold::with(app, "optional", &[ONE]).await;
    t.marked(app, 3, 10, &[step("started")]).await;
    let outcome = t.later(app, 11, changing(None, Some(TWO))).await;
    assert_eq!(outcome, "cannot_store");
    assert_eq!(standing().await, at_first(&[ONE]));
    t
}

#[laravel::test]
async fn f021_as4_16_one_made_too_late_waits_until_the_start_is_undone(app: Application) {
    let t = too_late(&app).await;
    t.f.decide(&app, 11, "accept").await;
    assert_eq!(standing().await, at_first(&[ONE]), "the start stands");
    t.f.decide(&app, 11, "accept_anyway").await;
    assert_eq!(standing().await, at_first(&[ONE]), "not even anyway");

    t.marked(&app, 12, 12, &[undo(3)]).await;
    t.f.decide(&app, 11, "accept").await;
    assert_eq!(standing().await, at_first(&[ONE, TWO]));
    assert_eq!(changes().await[0].user_id, t.f.ana.user);
    assert_history_agrees().await;
}

#[laravel::test]
async fn f021_as4_16_one_that_the_owner_refuses_changes_nothing(app: Application) {
    let t = too_late(&app).await;
    t.f.decide(&app, 11, "refuse").await;
    assert_eq!(standing().await, at_first(&[ONE]));
    assert!(changes().await.is_empty());
}

#[laravel::test]
async fn f021_as4_16_a_start_that_arrives_later_leaves_the_change(app: Application) {
    let t = Sold::with(&app, "optional", &[ONE]).await;
    let outcome = t.later(&app, 11, changing(None, Some(TWO))).await;
    assert_eq!(outcome, "stored");
    t.started_by_ben(&app, 10).await;
    assert_eq!(standing().await, at_first(&[ONE, TWO]));
    assert_history_agrees().await;
}

#[laravel::test]
async fn f021_as5_2_a_sale_without_an_order_never_changes(app: Application) {
    let f = shoes(&app).await;
    let photo = [(ONE, 0)];
    let line = with_photos(f.shoes("optional", "no"), &photo);
    assert_eq!(
        outcomes(&app, &[f.sale(2, &[line], None)]).await,
        ["stored"]
    );
    let t = Sold { f };
    assert_eq!(
        t.later(&app, 3, changing(None, Some(TWO))).await,
        "cannot_store"
    );
    assert_eq!(standing().await, at_first(&[ONE]));
}

#[laravel::test]
async fn f021_fr029_the_same_record_twice_is_one_change(app: Application) {
    let t = Sold::with(&app, "optional", &[]).await;
    let record =
        t.f.ana
            .record(3, "photos", t.at(3), changing(None, Some(ONE)));
    for _ in 0..2 {
        let answer = t.f.answer(&app, &record).await;
        assert_eq!(answer["result"], "stored", "{answer}");
        assert_eq!(shown(&answer["body"]), [fingerprint(ONE)]);
    }
    assert_eq!(changes().await.len(), 1);
}

#[laravel::test]
async fn f021_fr029_two_devices_replace_the_same_photo(app: Application) {
    let t = Sold::with(&app, "required", &[ONE]).await;
    t.now(&app, changing(Some(ONE), Some(TWO))).await;
    let second = changing(Some(ONE), Some(THREE));
    let refusal = t.refused(&app, second.clone(), "photo_changed").await;
    assert_eq!(shown(&refusal["order"]), [fingerprint(TWO)], "as it is now");
    assert_eq!(t.later(&app, 3, second).await, "cannot_store");
    assert_eq!(standing().await, at_first(&[TWO]));
}

#[laravel::test]
async fn f021_fr007_a_sixth_photo_is_refused_and_a_replaced_one_is_not(app: Application) {
    let five: [&[u8]; 5] = [ONE, TWO, THREE, b"four", b"five"];
    let t = Sold::with(&app, "optional", &five).await;
    let sixth = changing(None, Some(b"six"));
    t.refused(&app, sixth.clone(), "photos_full").await;
    assert_eq!(t.later(&app, 3, sixth).await, "cannot_store");
    t.now(&app, changing(Some(TWO), Some(b"six"))).await;
    let now: [&[u8]; 5] = [ONE, b"six", THREE, b"four", b"five"];
    assert_eq!(standing().await, at_first(&now));
}

#[laravel::test]
async fn f021_fr029_what_is_not_in_the_sale_is_refused(app: Application) {
    let t = Sold::lines(&app, |f| {
        let first = with_photos(cleaning(f, 2, "optional"), &[(ONE, 0)]);
        vec![first, cleaning(f, 1, "no")]
    })
    .await;
    let add = || changing(None, Some(TWO));
    for (what, data) in [
        ("neither", changing(None, None)),
        ("no such line", of(add(), 3, None, 1)),
        ("no such part", of(add(), 1, Some(1), 1)),
        ("no such piece", of(add(), 1, None, 3)),
        ("it asked for none", of(add(), 2, None, 1)),
        ("twice the same", changing(None, Some(ONE))),
        ("the same again", changing(Some(ONE), Some(ONE))),
    ] {
        let body = t.refused(&app, data, "invalid").await;
        assert_eq!(body["order"], Value::Null, "{what}");
    }
    let mut early = add();
    early["adds"]["before_ms"] = json!(86_400_001);
    let answer = record(&app, &t.f.ana.token, "photos", early).await;
    answer.assert_status(422);
    assert_eq!(standing().await, at_first(&[ONE]));
}

#[laravel::test]
async fn f021_fr029_the_order_of_another_shop_is_not_found(app: Application) {
    let t = Sold::with(&app, "optional", &[]).await;
    let mut data = changing(None, Some(ONE));
    data["order"] = json!({ "id": Uuid::max() });
    t.refused(&app, data, "not_found").await;
    assert!(changes().await.is_empty());
}

#[laravel::test]
async fn f021_fr016_the_history_has_each_change_and_finds_a_changed_row(app: Application) {
    let t = Sold::with(&app, "required", &[ONE]).await;
    t.now(&app, changing(Some(ONE), Some(TWO))).await;
    let change = changes().await.remove(0);
    let entry = AuditEntry::query().filter(AuditEntry::entity_id.eq(change.id));
    let entry = entry.first_or_fail().await.unwrap();
    let data: Value = serde_json::from_str(&entry.data).unwrap();
    assert_eq!(data["change"], "replaced");
    assert_eq!(data["removed"]["sha256"], fingerprint(ONE));
    assert_eq!(data["added"]["sha256"], fingerprint(TWO));
    assert!(history_mismatch().await.is_none());

    f010::f003::ledger::run("DROP TRIGGER service_photo_changes_no_update")
        .await
        .unwrap();
    f010::f003::ledger::run("UPDATE service_photo_changes SET ts_ms = ts_ms - 1")
        .await
        .unwrap();
    assert!(history_mismatch().await.is_some(), "the time of the change");
    f010::f003::ledger::run("UPDATE service_photo_changes SET ts_ms = ts_ms + 1")
        .await
        .unwrap();
    assert!(history_mismatch().await.is_none());

    f010::f003::ledger::run("DROP TRIGGER service_photos_no_update")
        .await
        .unwrap();
    let other = fingerprint(THREE);
    f010::f003::ledger::run(&format!(
        "UPDATE service_photos SET sha256 = '{other}' WHERE change_id IS NOT NULL"
    ))
    .await
    .unwrap();
    assert!(history_mismatch().await.is_some(), "the picture");
}

/// The entry of a sale lists its photos item by item.
#[laravel::test]
async fn f021_fr029_the_history_agrees_with_photos_of_several_single_items(app: Application) {
    Sold::lines(&app, |f| {
        let two = with_photos(cleaning(f, 2, "optional"), &[(ONE, 1_000), (TWO, 1_000)]);
        vec![with_photos_of(two, 2, &[(THREE, 1_000)])]
    })
    .await;
    assert!(history_mismatch().await.is_none());
}

async fn history_mismatch() -> Option<app::models::ChainStatus> {
    app::services::sales_ledger::check().await.unwrap()
}

/// The owner's queue page, where a photo is changed with a file.
impl Sold {
    async fn draft(&self, photo: &[u8]) -> String {
        let shop = self.f.kit.pos.shop.id;
        photo_drafts::keep(shop, photo.to_vec().into())
            .await
            .unwrap()
    }

    /// The owner sends a change of the first single item: the page it lands on.
    async fn owner(&self, app: &Application, key: &str, change: Value) -> AssertablePage {
        let mut body = json!({ "submit_key": key, "line": 1, "piece": 1 });
        let change = change.as_object().unwrap().clone();
        body.as_object_mut().unwrap().extend(change);
        app.post(format!("/orders/{}/photos", order(1).await.order.id))
            .acting_as(&self.f.kit.pos.owner)
            .from(&self.f.kit.pos.path("/queue"))
            .json(&body)
            .follow_redirects()
            .await
            .assert_inertia()
    }
}

/// A light photo of its own size.
fn light(side: u32) -> Vec<u8> {
    light_photo(side, 100)
}

#[laravel::test]
async fn f021_as4_13_the_owner_adds_replaces_and_removes_in_the_queue(app: Application) {
    let _disk = storage::fake("service-photos").unwrap();
    let s = Sold::with(&app, "required", &[ONE]).await;
    let (two, three) = (light(200), light(300));
    let photos = "orders.0.items.0.photos";

    let adds = s.draft(&two).await;
    let page = s
        .owner(&app, &"a".repeat(32), json!({ "adds": adds }))
        .await;
    let page = page
        .equals("orders.0.items.0.line", 1)
        .equals("orders.0.items.0.asks_photo", "required")
        .equals("orders.0.items.0.open_pieces", json!([1]));
    page.equals(&format!("{photos}.1.sha256"), json!(fingerprint(&two)))
        .equals(&format!("{photos}.1.state"), "here");
    let change = changes().await.remove(0);
    assert_eq!(change.change, PhotoChange::Added);
    assert_eq!(change.user_id, s.f.kit.pos.owner.id);
    assert_eq!(change.phone_id, None);
    let photo = ServicePhoto::query().filter(ServicePhoto::change_id.eq(change.id));
    let photo = photo.first_or_fail().await.unwrap();
    assert_eq!(photo.taken_ms, change.ts_ms, "the time of the change");

    let adds = s.draft(&three).await;
    let replaces = json!({ "removes": fingerprint(ONE), "adds": adds });
    s.owner(&app, &"b".repeat(32), replaces).await;
    assert_eq!(standing().await, at_first(&[&three, &two]));

    let removes = json!({ "removes": fingerprint(&two) });
    let page = s.owner(&app, &"c".repeat(32), removes).await;
    page.has_count(photos, 1);
    assert_eq!(standing().await, at_first(&[&three]));
    assert!(history_mismatch().await.is_none());

    let last = json!({ "removes": fingerprint(&three) });
    let page = s.owner(&app, &"d".repeat(32), last).await;
    page.equals("errors._code", "photo_needed").equals(
        "errors.removes",
        "This item needs a photo. Replace this one instead.",
    );
}

#[laravel::test]
async fn f021_as4_13_the_same_click_twice_is_one_change(app: Application) {
    let _disk = storage::fake("service-photos").unwrap();
    let s = Sold::with(&app, "optional", &[]).await;
    let adds = s.draft(&light(200)).await;
    for _ in 0..2 {
        let page = s
            .owner(&app, &"a".repeat(32), json!({ "adds": adds }))
            .await;
        page.has_count("orders.0.items.0.photos", 1)
            .missing("errors._code");
    }
    assert_eq!(changes().await.len(), 1);
}

#[laravel::test]
async fn f021_as4_13_a_file_that_is_gone_changes_nothing(app: Application) {
    let _disk = storage::fake("service-photos").unwrap();
    let s = Sold::with(&app, "required", &[ONE]).await;
    let replaces = json!({ "removes": fingerprint(ONE), "adds": fingerprint(TWO) });
    let page = s.owner(&app, &"a".repeat(32), replaces).await;
    page.equals("errors._code", "photo_gone")
        .equals("errors.adds", "Choose this photo again.");
    assert_eq!(standing().await, at_first(&[ONE]));
    assert!(changes().await.is_empty());
}

#[laravel::test]
async fn f021_as4_15_the_owner_is_refused_after_the_start(app: Application) {
    let _disk = storage::fake("service-photos").unwrap();
    let s = Sold::with(&app, "optional", &[ONE]).await;
    s.marked(&app, 3, 3, &[step("started")]).await;
    let adds = s.draft(&light(200)).await;
    let page = s
        .owner(&app, &"a".repeat(32), json!({ "adds": adds }))
        .await;
    page.equals("errors._code", "photos_locked")
        .equals("orders.0.items.0.open_pieces", json!([]))
        .has_count("orders.0.items.0.photos", 1);
    assert!(changes().await.is_empty());
}

#[laravel::test]
async fn f021_as4_13_only_the_owner_changes_them_on_the_web(app: Application) {
    let s = Sold::with(&app, "optional", &[ONE]).await;
    let body = json!({
        "submit_key": "a".repeat(32), "line": 1, "piece": 1, "removes": fingerprint(ONE),
    });
    for user in [&s.f.kit.pos.ana, &s.f.kit.pos.stranger] {
        app.post(format!("/orders/{}/photos", order(1).await.order.id))
            .acting_as(user)
            .json(&body)
            .await
            .assert_status(403);
    }
    app.swap(AuditGate::new(false));
    let removes = json!({ "removes": fingerprint(ONE) });
    let page = s.owner(&app, &"a".repeat(32), removes).await;
    page.equals("errors._code", "audit_broken");
    assert!(changes().await.is_empty());
}
