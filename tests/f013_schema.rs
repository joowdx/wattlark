//! 013 data-model.md: what the database itself refuses about times, overlapping shifts, and the
//! records and sign-ins of the shop's tablets.

mod f003_common;

use app::models::{CatalogueItem, Phone, Sale, Shift, Shop, User};
use f003_common::ledger::{refused, run};
use laravel::str::{Uuid, random, uuid7};
use laravel::testing::prelude::*;

struct Rows {
    owner: User,
    shop: Shop,
    phone: Phone,
}

async fn rows() -> Rows {
    let owner = User::factory().create().await.unwrap();
    let shop = Shop::factory().create().await.unwrap();
    let phone = Phone::factory()
        .recycle(&shop)
        .recycle(&owner)
        .create()
        .await
        .unwrap();
    Rows { owner, shop, phone }
}

fn text(value: Option<&str>) -> String {
    value.map_or("NULL".to_owned(), |v| format!("'{v}'"))
}

/// What a `phone_records` row says, beyond its tablet, attendant and times.
struct Record<'a> {
    id: Uuid,
    key: &'a str,
    seq: i64,
    kind: Option<&'a str>,
    user: bool,
    sign_in: Option<Uuid>,
    outcome: &'a str,
    held_reason: Option<&'a str>,
    waits_for: Option<&'a str>,
}

impl Rows {
    async fn shift(&self) -> Shift {
        Shift::factory()
            .recycle(&self.shop)
            .recycle(&self.owner)
            .create()
            .await
            .unwrap()
    }

    /// A shift opened and closed now.
    async fn closed(&self) -> Shift {
        Shift::factory()
            .recycle(&self.shop)
            .recycle(&self.owner)
            .closed(self.owner.id)
            .create()
            .await
            .unwrap()
    }

    /// A shift opened with `columns` set to `values`, besides who and where.
    fn opening(&self, columns: &str, values: &str) -> String {
        format!(
            "INSERT INTO shifts (id, shop_id, opened_by, float_minor, {columns})
             VALUES ('{}', '{}', '{}', 0, {values})",
            uuid7(),
            self.shop.id,
            self.owner.id
        )
    }

    fn sale(&self, shift: Uuid, times: &str, key: &str, phone: Option<Uuid>) -> String {
        let phone = phone.map(|p| p.to_string());
        format!(
            "INSERT INTO sales (id, shop_id, shift_id, recorded_by, ts_ms, arrived_ms, payment,
                                total_minor, submit_key, phone_id)
             VALUES ('{}', '{}', '{shift}', '{}', {times}, 'cash', 100, '{key}', {})",
            uuid7(),
            self.shop.id,
            self.owner.id,
            text(phone.as_deref())
        )
    }

    async fn sign_in(&self) -> Uuid {
        let id = uuid7();
        accepted(&self.sign_in_row(id, &hash())).await;
        id
    }

    fn sign_in_row(&self, id: Uuid, key_hash: &str) -> String {
        format!(
            "INSERT INTO phone_sign_ins (id, shop_id, phone_id, user_id, key_hash, from_ms)
             VALUES ('{id}', '{}', '{}', '{}', '{key_hash}', 1)",
            self.shop.id, self.phone.id, self.owner.id
        )
    }

    fn record(&self, r: &Record<'_>, times: &str) -> String {
        let (sign_in, user) = (
            r.sign_in.map(|s| s.to_string()),
            r.user.then(|| self.owner.id.to_string()),
        );
        format!(
            "INSERT INTO phone_records (id, shop_id, phone_id, record_key, seq, kind, user_id,
                 sign_in_id, made_ms, arrived_ms, payload, outcome, held_reason, waits_for_key)
             VALUES ('{}', '{}', '{}', '{}', {}, {}, {}, {}, {times}, '{{}}', '{}', {}, {})",
            r.id,
            self.shop.id,
            self.phone.id,
            r.key,
            r.seq,
            text(r.kind),
            text(user.as_deref()),
            text(sign_in.as_deref()),
            r.outcome,
            text(r.held_reason),
            text(r.waits_for)
        )
    }
}

fn stored(sign_in: Uuid, key: &str) -> Record<'_> {
    Record {
        id: uuid7(),
        key,
        seq: 1,
        kind: Some("sale"),
        user: true,
        sign_in: Some(sign_in),
        outcome: "stored",
        held_reason: None,
        waits_for: None,
    }
}

fn held(sign_in: Uuid, key: &str) -> Record<'_> {
    Record {
        outcome: "held",
        held_reason: Some("gcash_ref_used"),
        ..stored(sign_in, key)
    }
}

fn hash() -> String {
    random(64).to_lowercase()
}

async fn accepted(sql: &str) {
    assert_eq!(run(sql).await.map(|_| ()), Ok(()), "{sql}");
}

async fn refused_with(sql: &str, words: &str) {
    let error = run(sql).await.expect_err("the database accepted it");
    assert!(error.contains(words), "{error}: {sql}");
}

#[laravel::test]
async fn f013_schema_nothing_arrives_before_it_was_made(_app: Application) {
    let r = rows().await;
    let shift = r.shift().await;
    let key = || random(32);
    refused_with(&r.sale(shift.id, "5, 4", &key(), None), "CHECK").await;
    accepted(&r.sale(shift.id, "5, 5", &key(), None)).await;
    accepted(&r.sale(shift.id, "5, 9", &key(), None)).await;

    let sale = Sale::query().first().await.unwrap().unwrap();
    let request = |times: &str| {
        format!(
            "INSERT INTO void_requests (id, shop_id, sale_id, reason, requested_by, ts_ms,
                                        arrived_ms)
             VALUES ('{}', '{}', '{}', 'Wrong item', '{}', {times})",
            uuid7(),
            r.shop.id,
            sale.id,
            r.owner.id
        )
    };
    refused_with(&request("5, 4"), "CHECK").await;
    accepted(&request("5, 6")).await;

    let item = CatalogueItem::factory()
        .recycle(&r.shop)
        .product("sachet")
        .create()
        .await
        .unwrap();
    let entry = |times: &str| {
        format!(
            "INSERT INTO stock_entries (id, shop_id, item_id, type, delta, recorded_by, ts_ms,
                                        arrived_ms)
             VALUES ('{}', '{}', '{}', 'stock_in', 1, '{}', {times})",
            uuid7(),
            r.shop.id,
            item.id,
            r.owner.id
        )
    };
    refused_with(&entry("5, 4"), "CHECK").await;
    accepted(&entry("5, 6")).await;

    let sign_in = r.sign_in().await;
    let (early, late) = (key(), key());
    refused_with(&r.record(&stored(sign_in, &early), "5, 4"), "CHECK").await;
    accepted(&r.record(&stored(sign_in, &late), "5, 6")).await;
}

#[laravel::test]
async fn f013_schema_a_shift_keeps_both_its_times(_app: Application) {
    let r = rows().await;
    let columns = "opened_ms, opened_arrived_ms";
    refused_with(&r.opening(columns, "5, 4"), "CHECK").await;
    accepted(&r.opening(columns, "5, 6")).await;
    let close = |times: &str| {
        format!(
            "UPDATE shifts SET closed_by = '{}', counted_minor = 0, expected_minor = 0,
                               gcash_minor = 0, {times}",
            r.owner.id
        )
    };
    let by = "closed_ms = 9, closed_arrived_ms = 8, closed_certain = 1";
    refused_with(&close(by), "CHECK").await;
    refused_with(&close("closed_ms = 9"), "CHECK").await;
    refused_with(&close("closed_ms = 9, closed_arrived_ms = 9"), "CHECK").await;
    refused_with(
        "UPDATE shifts SET closed_key = 'abcdefghijklmnopq'",
        "CHECK",
    )
    .await;
    for set in [
        "opened_arrived_ms = 7",
        "opened_certain = 0",
        "opened_key = 'abcdefghijklmnopq'",
        "overlaps_id = id",
    ] {
        refused_with(&format!("UPDATE shifts SET {set}"), "only be closed").await;
    }
    accepted(&close(
        "closed_ms = 9, closed_arrived_ms = 12, closed_certain = 0,
         closed_key = 'abcdefghijklmnopq'",
    ))
    .await;
}

#[laravel::test]
async fn f013_schema_a_second_open_shift_names_the_one_it_overlaps(_app: Application) {
    let r = rows().await;
    let first = r.shift().await;
    let columns = "opened_ms, opened_arrived_ms";
    refused(&r.opening(columns, "5, 6")).await;
    let overlap = format!("5, 6, '{}'", first.id);
    let columns = "opened_ms, opened_arrived_ms, overlaps_id";
    refused_with(&r.opening(columns, &overlap), "CHECK").await;

    let columns = "opened_ms, opened_arrived_ms, overlaps_id, opened_key";
    let key = random(32);
    let overlapping = r.opening(columns, &format!("{overlap}, '{key}'"));
    accepted(&overlapping).await;
    // The same record's key opens one shift only.
    refused_with(
        &r.opening(columns, &format!("{overlap}, '{key}'")),
        "UNIQUE",
    )
    .await;

    let other = Shop::factory().create().await.unwrap();
    let theirs = Shift::factory()
        .recycle(&other)
        .recycle(&r.owner)
        .create()
        .await
        .unwrap();
    let values = format!("5, 6, '{}', '{}'", theirs.id, random(32));
    refused(&r.opening(columns, &values)).await;
}

#[laravel::test]
async fn f013_schema_a_closed_shift_takes_only_a_tablets_record(_app: Application) {
    let r = rows().await;
    let shift = r.closed().await;
    let sign_in = r.sign_in().await;
    let (key, other) = (random(32), random(32));
    let phone = Some(r.phone.id);
    refused_with(&r.sale(shift.id, "1, 2", &key, phone), "open shift").await;

    accepted(&r.record(&stored(sign_in, &key), "1, 2")).await;
    refused_with(&r.sale(shift.id, "1, 2", &other, phone), "open shift").await;
    refused_with(&r.sale(shift.id, "1, 2", &key, None), "open shift").await;
    accepted(&r.sale(shift.id, "1, 2", &key, phone)).await;
}

#[laravel::test]
async fn f013_schema_a_void_request_is_stored_once(_app: Application) {
    let r = rows().await;
    let shift = r.shift().await;
    for _ in 0..2 {
        accepted(&r.sale(shift.id, "1, 1", &random(32), None)).await;
    }
    let sales = Sale::query().get().await.unwrap();
    let request = |sale: &Sale, key: &str| {
        format!(
            "INSERT INTO void_requests (id, shop_id, sale_id, reason, requested_by, ts_ms,
                                        arrived_ms, submit_key)
             VALUES ('{}', '{}', '{}', 'Wrong item', '{}', 1, 1, '{key}')",
            uuid7(),
            r.shop.id,
            sale.id,
            r.owner.id
        )
    };
    refused_with(&request(&sales[0], "short"), "CHECK").await;
    accepted(&request(&sales[0], "abcdefghijklmnopq")).await;
    refused_with(&request(&sales[1], "abcdefghijklmnopq"), "UNIQUE").await;
}

#[laravel::test]
async fn f013_schema_a_sign_in_ends_once(_app: Application) {
    let r = rows().await;
    let id = r.sign_in().await;
    // One live sign-in per tablet and attendant.
    refused_with(&r.sign_in_row(uuid7(), &hash()), "UNIQUE").await;
    let set = |what: &str| format!("UPDATE phone_sign_ins SET {what} WHERE id = '{id}'");
    refused_with(&set("ended_ms = 9"), "CHECK").await;
    refused_with(&set("ended_ms = 9, end_reason = 'idle'"), "CHECK").await;
    refused_with(&set(&format!("key_hash = '{}'", hash())), "once").await;
    refused_with(&set("from_ms = 2"), "once").await;
    accepted(&set("ended_ms = 9, end_reason = 'renewed'")).await;
    refused_with(&set("ended_ms = 10"), "once").await;
    refused_with(&set("ended_ms = NULL, end_reason = NULL"), "once").await;
    refused("DELETE FROM phone_sign_ins").await;
    accepted(&r.sign_in_row(uuid7(), &hash())).await;
}

#[laravel::test]
async fn f013_schema_a_session_ends_as_replaced_never_as_idle(_app: Application) {
    let r = rows().await;
    let sign_in = r.sign_in().await;
    accepted(&format!(
        "INSERT INTO phone_sessions (id, shop_id, phone_id, user_id, token_hash, started_ms,
                                     last_active_ms, sign_in_id)
         VALUES ('{}', '{}', '{}', '{}', '{}', 1, 1, '{sign_in}')",
        uuid7(),
        r.shop.id,
        r.phone.id,
        r.owner.id,
        hash()
    ))
    .await;
    let end =
        |reason: &str| format!("UPDATE phone_sessions SET ended_ms = 2, end_reason = '{reason}'");
    refused_with(
        "UPDATE phone_sessions SET sign_in_id = NULL",
        "never reopens",
    )
    .await;
    refused_with(&end("idle"), "CHECK").await;
    accepted(&end("replaced")).await;
}

#[laravel::test]
async fn f013_schema_a_record_is_kept_once_with_its_outcome(_app: Application) {
    let r = rows().await;
    let sign_in = r.sign_in().await;
    let key = || random(32);
    let first = key();
    accepted(&r.record(&stored(sign_in, &first), "1, 2")).await;
    refused_with(&r.record(&stored(sign_in, &first), "1, 2"), "UNIQUE").await;

    let k = key();
    let bad = [
        Record {
            seq: 0,
            ..stored(sign_in, &k)
        },
        Record {
            key: "short",
            ..stored(sign_in, &k)
        },
        Record {
            kind: Some("refund"),
            ..stored(sign_in, &k)
        },
        Record {
            kind: None,
            ..stored(sign_in, &k)
        },
        Record {
            outcome: "lost",
            ..stored(sign_in, &k)
        },
        Record {
            user: false,
            ..stored(sign_in, &k)
        },
        Record {
            sign_in: None,
            ..stored(sign_in, &k)
        },
        Record {
            held_reason: Some("cannot_store"),
            ..stored(sign_in, &k)
        },
        Record {
            waits_for: Some(&first),
            ..stored(sign_in, &k)
        },
        Record {
            held_reason: None,
            ..held(sign_in, &k)
        },
        Record {
            held_reason: Some("bored"),
            ..held(sign_in, &k)
        },
        Record {
            user: false,
            ..held(sign_in, &k)
        },
        Record {
            sign_in: None,
            ..held(sign_in, &k)
        },
        Record {
            kind: None,
            ..held(sign_in, &k)
        },
    ];
    for record in &bad {
        refused_with(&r.record(record, "1, 2"), "CHECK").await;
    }

    let (a, b, c, d) = (key(), key(), key(), key());
    let good = [
        held(sign_in, &a),
        Record {
            held_reason: Some("waits_for_held"),
            waits_for: Some(&a),
            ..held(sign_in, &b)
        },
        Record {
            held_reason: Some("unknown_sign_in"),
            user: false,
            sign_in: None,
            ..held(sign_in, &c)
        },
        Record {
            held_reason: Some("unreadable"),
            kind: None,
            user: false,
            sign_in: None,
            ..held(sign_in, &d)
        },
    ];
    for record in &good {
        accepted(&r.record(record, "1, 2")).await;
    }
    refused("UPDATE phone_records SET outcome = outcome").await;
    refused("DELETE FROM phone_records").await;
}

#[laravel::test]
async fn f013_schema_one_decision_for_a_held_record(_app: Application) {
    let r = rows().await;
    let sign_in = r.sign_in().await;
    let (k1, k2) = (random(32), random(32));
    let (kept, waiting) = (stored(sign_in, &k1), held(sign_in, &k2));
    accepted(&r.record(&kept, "1, 2")).await;
    accepted(&r.record(&waiting, "1, 2")).await;
    let decide = |record: Uuid, outcome: &str, reason: &str| {
        format!(
            "INSERT INTO held_decisions (id, shop_id, record_id, outcome, reason, decided_by,
                                         ts_ms)
             VALUES ('{}', '{}', '{record}', '{outcome}', '{reason}', '{}', 3)",
            uuid7(),
            r.shop.id,
            r.owner.id
        )
    };
    refused_with(&decide(kept.id, "accept", "fine"), "held").await;
    refused_with(&decide(waiting.id, "accept", " "), "CHECK").await;
    refused_with(&decide(waiting.id, "later", "fine"), "CHECK").await;
    accepted(&decide(waiting.id, "refuse", "Typed twice")).await;
    refused_with(&decide(waiting.id, "accept", "fine"), "UNIQUE").await;
    refused("UPDATE held_decisions SET reason = 'edited'").await;
    refused("DELETE FROM held_decisions").await;
}

#[laravel::test]
async fn f013_schema_a_stretch_without_contact_is_kept(_app: Application) {
    let r = rows().await;
    let stretch = |times: &str| {
        format!(
            "INSERT INTO phone_stretches (id, shop_id, phone_id, from_ms, to_ms)
             VALUES ('{}', '{}', '{}', {times})",
            uuid7(),
            r.shop.id,
            r.phone.id
        )
    };
    refused_with(&stretch("5, 4"), "CHECK").await;
    accepted(&stretch("5, 9")).await;
    refused("UPDATE phone_stretches SET to_ms = 10").await;
    refused("DELETE FROM phone_stretches").await;

    let waiting = |n: i64| {
        format!(
            "UPDATE phones SET last_seen_ms = 5, contact_due_ms = 6, waiting = {n}
             WHERE id = '{}'",
            r.phone.id
        )
    };
    accepted(&waiting(3)).await;
    refused_with(&waiting(-1), "CHECK").await;
}
