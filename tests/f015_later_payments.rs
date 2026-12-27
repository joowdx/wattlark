//! 015 US9 with 014 US8: a method that took the money of an unpaid order was used as well, and a
//! payment that waited shows the owner that its method was deleted meanwhile.

use crate::f014_tablet;

use app::actions::payment_methods;
use app::models::{LaterPayment, PaymentMethod, PaymentMethodVersion};
use app::support::now_ms;
use f014_tablet::f013::{by_method, shift_of};
use f014_tablet::*;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const REFERENCE: &str = "0012345678901";

/// Ana's shift with one unpaid wash, and a method that nothing was paid with.
async fn owed(app: &Application) -> (Kit, Signed, PaymentMethodVersion, i64) {
    let (kit, ana, from) = hour(app).await;
    let sold = [
        ana.record(1, "shift_open", from, opening()),
        ana.record(2, "sale", from + MINUTE, unpaid(&kit, 1, 1)),
    ];
    assert_eq!(outcomes(app, &sold).await, ["stored", "stored"]);
    let card = kit.pos.method("Card").await;
    (kit, ana, card, from + 2 * MINUTE)
}

/// The money of the order, paid by `method`.
fn paid_by(method: &PaymentMethodVersion) -> Value {
    let mut data = paid(2, 1);
    by_method(&mut data, method, REFERENCE);
    data
}

async fn delete(kit: &Kit, method: &PaymentMethodVersion) -> laravel::Result<PaymentMethodVersion> {
    let method = PaymentMethod::find_or_fail(method.method_id).await.unwrap();
    payment_methods::delete(kit.pos.owner.id, &method, now_ms()).await
}

async fn assert_used(kit: &Kit, method: &PaymentMethodVersion) {
    let refused = delete(kit, method).await.unwrap_err().to_string();
    assert!(refused.contains("Card has been used"), "{refused}");
}

#[laravel::test]
async fn f015_sc010_a_method_that_only_took_a_later_payment_is_kept(app: Application) {
    let (kit, ana, card, _) = owed(&app).await;
    stored(&app, &ana.token, "payment", paid_by(&card)).await;
    assert_used(&kit, &card).await;
}

#[laravel::test]
async fn f015_sc010_an_undone_later_payment_keeps_its_method(app: Application) {
    let (kit, ana, card, _) = owed(&app).await;
    stored(&app, &ana.token, "payment", paid_by(&card)).await;
    let payment = LaterPayment::query().first_or_fail().await.unwrap();
    app.post(format!("/payments/{}/undo", payment.id))
        .acting_as(&kit.pos.owner)
        .form([("reason", "Wrong order")])
        .await
        .assert_redirect();
    assert_eq!(order(1).await.owed_minor, Some(6_000));
    assert_used(&kit, &card).await;
}

#[laravel::test]
async fn f015_sc010_a_later_payment_that_waits_for_the_owner_keeps_its_method(app: Application) {
    let (kit, ana, card, from) = owed(&app).await;
    let mut unreadable = paid_by(&card);
    unreadable["amount_minor"] = json!("six thousand");
    let waits = [ana.record(3, "payment", from, unreadable)];
    assert_eq!(outcomes(&app, &waits).await, ["unreadable"]);
    assert_eq!(LaterPayment::query().count().await.unwrap(), 0);
    assert_used(&kit, &card).await;
}

/// The tablet did not know: the customer paid into the account it showed.
#[laravel::test]
async fn f015_as9_8_a_waiting_later_payment_by_a_deleted_method_is_stored_and_marked(
    app: Application,
) {
    let (kit, ana, card, from) = owed(&app).await;
    delete(&kit, &card).await.unwrap();
    let payment = [ana.record(3, "payment", from, paid_by(&card))];
    assert_eq!(outcomes(&app, &payment).await, ["stored"]);
    app.get(format!("/shifts/{}", shift_of(1).await.id))
        .acting_as(&kit.pos.owner)
        .await
        .assert_inertia()
        .equals("sales.0.payments.0.method.name", "Card")
        .equals("sales.0.payments.0.deleted_method", true)
        .equals("sales.0.payments.0.old_details", false);
}
