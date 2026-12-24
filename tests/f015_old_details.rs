//! 015 AS7-2: a sale keeps the method as the tablet showed it, and the owner sees when that was
//! no longer how the method was (research R6).

#[path = "f013_common/mod.rs"]
mod f013_common;

use app::models::{PaymentCode, PaymentMethod, PaymentMethodVersion, PaymentMethodVersionFactory};
use f013_common::f010::f003::*;
use f013_common::f010::{Kit, kit, sign_in as attend, stored};
use f013_common::{MINUTE, Signed, by_method, hour, opening, outcomes, sachets};
use laravel::model::update;
use laravel::testing::prelude::*;
use serde_json::Value;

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

/// Each sale of the open shift, as the owner sees it, by its reference: made with old details?
async fn marks(app: &Application, kit: &Kit) -> Vec<(String, bool)> {
    let shift = last_sale().await.shift_id.unwrap();
    let page = app
        .get(format!("/shifts/{shift}"))
        .acting_as(&kit.pos.owner)
        .await
        .assert_inertia();
    let sales = page.prop("sales").unwrap().as_array().unwrap();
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
    app.get(format!(
        "/payment-methods/{}/sales?{within}",
        shown.method_id
    ))
    .acting_as(&kit.pos.owner)
    .await
    .assert_inertia()
    .equals("sales.0.method.name", "GCash")
    .equals("sales.0.old_details", true);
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
    app.get(kit.pos.path("/held-records"))
        .acting_as(&kit.pos.owner)
        .await
        .assert_inertia()
        .equals("open.0.content.old_details", true);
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
