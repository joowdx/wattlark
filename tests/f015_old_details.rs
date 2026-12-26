//! 015 AS7-2: a sale keeps the method as the tablet showed it, and the owner sees when that was
//! no longer how the method was (research R6). AS9-8: the same for a method deleted meanwhile, with a
//! mark of its own (R16).

#[path = "f013_common/mod.rs"]
mod f013_common;

use app::actions::payment_methods;
use app::models::{PaymentCode, PaymentMethod, PaymentMethodVersion, PaymentMethodVersionFactory};
use f013_common::f010::f003::*;
use f013_common::f010::{Kit, kit, sign_in as attend, stored};
use f013_common::{MINUTE, Signed, by_method, hour, opening, outcomes, sachets};
use laravel::model::update;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// The owner replaces `old` at `at_ms` with what `change` makes of a new version named the same.
async fn replaced(
    kit: &Kit,
    old: &PaymentMethodVersion,
    at_ms: i64,
    change: impl FnOnce(PaymentMethodVersionFactory) -> PaymentMethodVersionFactory,
) -> PaymentMethodVersion {
    update!(PaymentMethodVersion::query().filter(PaymentMethodVersion::id.eq(old.id)) {
        superseded_ms: Some(at_ms)
    })
    .await
    .unwrap();
    let method = PaymentMethod::find_or_fail(old.method_id).await.unwrap();
    let next = PaymentMethodVersion::factory()
        .recycle(&kit.pos.shop)
        .recycle(&kit.pos.owner)
        .recycle(&method)
        .named(&old.name)
        .state(move |v, _| v.from_ms(at_ms));
    change(next).create().await.unwrap()
}

async fn code_for(kit: &Kit, version: &PaymentMethodVersion) -> PaymentCode {
    let method = PaymentMethod::find_or_fail(version.method_id)
        .await
        .unwrap();
    let code = PaymentCode::factory()
        .recycle(&kit.pos.shop)
        .recycle(&kit.pos.owner);
    code.recycle(&method).create().await.unwrap()
}

/// The sale of record `seq`, in the shift of record 1.
fn sale_by(
    kit: &Kit,
    ana: &Signed,
    seq: i64,
    made_ms: i64,
    method: &PaymentMethodVersion,
) -> Value {
    let mut sale = sachets(kit, 1);
    by_method(&mut sale, method, &format!("00123456{seq}"));
    ana.record(seq, "sale", made_ms, sale)
}

/// The owner deletes `method`, which has no sale yet, at `at_ms`.
async fn deleted(kit: &Kit, method: &PaymentMethodVersion, at_ms: i64) {
    let method = PaymentMethod::find_or_fail(method.method_id).await.unwrap();
    payment_methods::delete(kit.pos.owner.id, &method, at_ms)
        .await
        .unwrap();
}

/// Each sale of the open shift, as the owner sees it, by its reference: made with old details?
async fn marks(app: &Application, kit: &Kit) -> Vec<(String, bool)> {
    let sales = shown(app, kit).await;
    let mut marks: Vec<(String, bool)> = sales
        .iter()
        .map(|s| {
            let reference = s["reference"].as_str().unwrap().to_owned();
            (reference, s["old_details"].as_bool().unwrap())
        })
        .collect();
    marks.sort();
    marks
}

/// The payments of the open shift's sales, as the owner sees them.
async fn shown(app: &Application, kit: &Kit) -> Vec<Value> {
    let shift = last_sale().await.shift_id.unwrap();
    let page = app
        .get(format!("/shifts/{shift}"))
        .acting_as(&kit.pos.owner)
        .await
        .assert_inertia();
    let sales = page.prop("sales").unwrap().as_array().unwrap().iter();
    sales.map(|s| s["payments"][0].clone()).collect()
}

#[laravel::test]
async fn f015_as7_2_a_waiting_sale_with_old_details_is_stored_and_marked(app: Application) {
    let (kit, ana, from) = hour(&app).await;
    let changed = from + 10 * MINUTE;
    let (mut before, mut after) = (Vec::new(), Vec::new());
    for (i, name) in ["Renamed", "Off", "New code", "New number"]
        .into_iter()
        .enumerate()
    {
        let shown = method_of(&kit.pos.shop, &kit.pos.owner, name, |v| {
            v.state(|v, _| v.from_ms(1))
        })
        .await;
        let code = code_for(&kit, &shown).await;
        replaced(&kit, &shown, changed, |v| match i {
            0 => v.named("Another name"),
            1 => v.off(),
            2 => v.code(&code),
            _ => v.state(|v, _| v.number("0917 555 0124".to_owned())),
        })
        .await;
        let seq = 2 + i as i64;
        before.push(sale_by(&kit, &ana, seq, changed - MINUTE, &shown));
        after.push(sale_by(&kit, &ana, seq + 4, changed + MINUTE, &shown));
    }
    let opened = ana.record(1, "shift_open", from, opening());
    let sent = [vec![opened], before, after].concat();
    assert_eq!(outcomes(&app, &sent).await, ["stored"; 9]);

    let expected = [
        ("001234562", false),
        ("001234563", false),
        ("001234564", false),
        ("001234565", false),
        ("001234566", true),
        ("001234567", true),
        ("001234568", true),
        ("001234569", true),
    ];
    let expected = expected.map(|(number, old)| (number.to_owned(), old));
    assert_eq!(marks(&app, &kit).await, expected);
}

#[laravel::test]
async fn f015_as7_2_the_sale_keeps_the_name_the_tablet_showed(app: Application) {
    let (kit, ana, from) = hour(&app).await;
    let shown = &kit.pos.gcash;
    replaced(&kit, shown, from, |v| v.named("GCash of the shop")).await;
    let sent = [
        ana.record(1, "shift_open", from, opening()),
        sale_by(&kit, &ana, 2, from + MINUTE, shown),
    ];
    assert_eq!(outcomes(&app, &sent).await, ["stored", "stored"]);

    let within = format!("shift={}", last_sale().await.shift_id.unwrap());
    let payments = format!("/payments-taken?method={}&{within}", shown.method_id);
    app.get(kit.pos.path(&payments))
        .acting_as(&kit.pos.owner)
        .await
        .assert_inertia()
        .equals("payments.data.0.method.name", "GCash")
        .equals("payments.data.0.old_details", true);
}

#[laravel::test]
async fn f015_as7_2_an_attended_sale_with_old_details_is_stored_and_marked(app: Application) {
    let kit = kit().await;
    let token = attend(&app, "ana").await;
    stored(&app, &token, "shift_open", opening()).await;
    let shown = kit.pos.gcash.clone();
    app.travel(1.minutes());
    kit.pos.changed(&shown, "GCash", false).await;
    app.travel(1.minutes());

    let mut sale = sachets(&kit, 1);
    sale.as_object_mut().unwrap().remove("shift");
    by_method(&mut sale, &shown, "0012345678901");
    stored(&app, &token, "sale", sale).await;

    assert_eq!(
        marks(&app, &kit).await,
        [("0012345678901".to_owned(), true)]
    );
}

/// Only the name, the code or number and whether it is on are what the customer was shown.
#[laravel::test]
async fn f015_other_changes_of_a_method_leave_no_mark(app: Application) {
    let (kit, ana, from) = hour(&app).await;
    let code = code_for(&kit, &kit.pos.gcash).await;
    let shown = &replaced(&kit, &kit.pos.gcash, from - MINUTE, |v| v.code(&code)).await;
    let tried = replaced(&kit, shown, from, |v| {
        v.code(&code).state(|v, _| v.takes_amount(Some(true)))
    })
    .await;
    // A clock that is a little behind: made just before the details it was made with.
    let ahead = from + 5 * MINUTE;
    let next = replaced(&kit, &tried, ahead, |v| v.named("GCash 2")).await;
    let sent = [
        ana.record(1, "shift_open", from, opening()),
        sale_by(&kit, &ana, 2, from + MINUTE, shown),
        sale_by(&kit, &ana, 3, ahead - MINUTE, &next),
    ];
    assert_eq!(outcomes(&app, &sent).await, ["stored"; 3]);

    let expected = [("001234562", false), ("001234563", false)];
    let expected = expected.map(|(number, old)| (number.to_owned(), old));
    assert_eq!(marks(&app, &kit).await, expected);
}

/// Held for its reference, it shows the mark as a stored one does.
#[laravel::test]
async fn f015_as7_2_a_held_sale_shows_the_mark(app: Application) {
    let (kit, ana, from) = hour(&app).await;
    let shown = &kit.pos.gcash;
    replaced(&kit, shown, from, |v| v.off()).await;
    let mut again = sachets(&kit, 1);
    by_method(&mut again, shown, "001234562");
    let sent = [
        ana.record(1, "shift_open", from, opening()),
        sale_by(&kit, &ana, 2, from + MINUTE, shown),
        ana.record(3, "sale", from + 2 * MINUTE, again),
    ];
    assert_eq!(
        outcomes(&app, &sent).await,
        ["stored", "stored", "reference_used"]
    );
    app.get(kit.pos.path("/held"))
        .acting_as(&kit.pos.owner)
        .await
        .assert_inertia()
        .equals("open.0.content.old_details", true);
}

/// The tablet did not know: the customer paid into the account it showed, before or after.
#[laravel::test]
async fn f015_as9_8_a_waiting_sale_by_a_deleted_method_is_stored_and_marked(app: Application) {
    let (kit, ana, from) = hour(&app).await;
    let gone = from + 10 * MINUTE;
    let card = method_of(&kit.pos.shop, &kit.pos.owner, "Card", |v| {
        v.state(|v, _| v.from_ms(1).number("0917 555 0199".to_owned()))
    })
    .await;
    deleted(&kit, &card, gone).await;
    let sent = [
        ana.record(1, "shift_open", from, opening()),
        sale_by(&kit, &ana, 2, gone - MINUTE, &card),
        sale_by(&kit, &ana, 3, gone + MINUTE, &card),
        sale_by(&kit, &ana, 4, gone + 2 * MINUTE, &kit.pos.gcash),
    ];
    assert_eq!(outcomes(&app, &sent).await, ["stored"; 4]);

    let sales = shown(&app, &kit).await;
    assert_eq!(sales.len(), 3);
    for sale in &sales {
        let by_card = sale["reference"] != "001234564";
        assert_eq!(sale["deleted_method"], by_card);
        assert_eq!(sale["old_details"], false);
        if by_card {
            assert_eq!(sale["method"]["name"], "Card");
        }
    }
    let shift = last_sale().await.shift_id.unwrap();
    app.get(format!("/shifts/{shift}"))
        .acting_as(&kit.pos.owner)
        .await
        .assert_inertia()
        .satisfies("shift.methods", |m: Value| {
            taken_by(&m, "Card") == 6_000 && taken_by(&m, "GCash") == 3_000
        });
    let payments = format!("/payments-taken?method={}&shift={shift}", card.method_id);
    app.get(kit.pos.path(&payments))
        .acting_as(&kit.pos.owner)
        .await
        .assert_inertia()
        .has_count("payments.data", 2)
        .equals(
            "payments.data.0.account",
            json!({ "number": "0917 555 0199" }),
        )
        .equals("payments.data.0.deleted_method", true);
}

/// Picked at the counter just before the owner deleted it.
#[laravel::test]
async fn f015_as9_8_an_attended_sale_by_a_deleted_method_is_stored_and_marked(app: Application) {
    let kit = kit().await;
    let token = attend(&app, "ana").await;
    stored(&app, &token, "shift_open", opening()).await;
    let picked = kit.pos.gcash.clone();
    deleted(&kit, &picked, app::support::now_ms()).await;

    let mut sale = sachets(&kit, 1);
    sale.as_object_mut().unwrap().remove("shift");
    by_method(&mut sale, &picked, "0012345678901");
    stored(&app, &token, "sale", sale).await;

    let sales = shown(&app, &kit).await;
    assert_eq!(sales[0]["deleted_method"], true);
    assert_eq!(sales[0]["old_details"], false);
}

#[laravel::test]
async fn f015_as9_8_a_held_sale_shows_that_its_method_is_deleted(app: Application) {
    let (kit, ana, from) = hour(&app).await;
    let card = kit.pos.method("Card").await;
    deleted(&kit, &card, from).await;
    let mut again = sachets(&kit, 1);
    by_method(&mut again, &card, "001234562");
    let sent = [
        ana.record(1, "shift_open", from, opening()),
        sale_by(&kit, &ana, 2, from + MINUTE, &card),
        ana.record(3, "sale", from + 2 * MINUTE, again),
    ];
    assert_eq!(
        outcomes(&app, &sent).await,
        ["stored", "stored", "reference_used"]
    );
    app.get(kit.pos.path("/held"))
        .acting_as(&kit.pos.owner)
        .await
        .assert_inertia()
        .equals("open.0.content.deleted_method", true)
        .equals("open.0.content.old_details", false);
}

/// No version of a method of this shop: nobody can tell where the money went.
#[laravel::test]
async fn f015_a_waiting_sale_by_an_unknown_method_is_held(app: Application) {
    let (kit, ana, from) = hour(&app).await;
    let elsewhere = method_of(&kit.pos.other_shop, &kit.pos.owner, "Elsewhere", |v| v).await;
    let sent = [
        ana.record(1, "shift_open", from, opening()),
        sale_by(&kit, &ana, 2, from + MINUTE, &elsewhere),
    ];
    let outcomes = outcomes(&app, &sent).await;
    assert_eq!(outcomes[0], "stored");
    assert_eq!(count("sales").await, 0);
    assert_eq!(outcomes[1], "cannot_store");
}
