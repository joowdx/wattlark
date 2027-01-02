//! 015 US6: a method without a payment code has a name and a number. The customer is shown the
//! number as the owner typed it, and a sale keeps the one it was made with.

use crate::f010_common as common;
use crate::f015_common;
use crate::f015_owner;

use app::models::{PaymentMethodVersion, Sale};
use app::services::sales_ledger;
use common::f003 as f003_common;
use common::{api_get, kit};
use f003_common::*;
use f015_common::*;
use f015_owner::*;
use laravel::inertia::AssertablePage;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const REFERENCE: &str = "0012345678901";
const BAD: &str = "Use 4 to 30 digits, at most 60 characters in all. Spaces, hyphens and a + in \
                   front are fine.";

/// Adds a method by `name` and `number` and gives it as it is stored.
async fn add_number(app: &Application, p: &Pos, name: &str, number: &str) -> PaymentMethodVersion {
    let form = [("name", name), ("number", number), ("asks_reference", "1")];
    add(app, p, &form).await.missing("errors._code");
    current(p, name).await
}

/// The account that Payments shows, by the sale's reference.
async fn account_of(
    app: &Application,
    p: &Pos,
    method: &PaymentMethodVersion,
    sale: &Sale,
) -> Value {
    let url = p.path(&format!(
        "/payments/taken?from=2020-01-01&method={}",
        method.method_id
    ));
    let page = app.get(url).acting_as(&p.owner).await.assert_inertia();
    let payments = page
        .prop("payments.data")
        .unwrap()
        .as_array()
        .unwrap()
        .clone();
    let shown = payments.iter().find(|p| p["sale_id"] == json!(sale.id));
    shown.expect("the sale is in the list")["account"].clone()
}

#[laravel::test]
async fn f015_as6_1_a_method_added_by_name_and_number_is_used_for_sales(app: Application) {
    let p = pos().await;
    let form = [
        ("name", "  Card "),
        ("number", " 0917 555 0199 "),
        ("asks_reference", "1"),
    ];
    let page = add(&app, &p, &form).await;
    let card = current(&p, "Card").await;
    page.flash("success", "Card added.")
        .has_count("methods", 2)
        .first("methods", |m| {
            m.equals("id", card.method_id)
                .equals("name", "Card")
                .equals("number", "0917 555 0199")
                .equals("active", true)
                .equals("asks_reference", true)
                .equals("code", Value::Null)
                .etc()
        });
    assert_eq!(count("payment_codes").await, 0);
    assert_eq!(offered(&app, &p).await, ["Card", "GCash"]);
    let sale = sell_by(&app, &p, card.id, Some(REFERENCE)).await;
    assert_eq!(sale.payment_ref.as_deref(), Some(REFERENCE));
    assert_eq!(
        account_of(&app, &p, &card, &sale).await,
        json!({ "number": "0917 555 0199" })
    );
}

#[laravel::test]
async fn f015_as6_4_a_code_takes_the_place_of_the_number(app: Application) {
    let p = pos().await;
    let old = add_number(&app, &p, "Bank", "0917 555 0199").await;
    let before = sell_by(&app, &p, old.id, Some(REFERENCE)).await;
    let content = example(BPI).content;
    give_code(&app, &p, &old, &[("content", &content)])
        .await
        .missing("errors._code")
        .flash("success", "Bank has its new code.");

    let now = current(&p, "Bank").await;
    assert_eq!(
        (now.method_id, now.number.as_deref()),
        (old.method_id, None)
    );
    let shown = row(&app, &p, "Bank").await;
    assert_eq!(shown["number"], Value::Null);
    assert_eq!(shown["code"]["account_end"], "8765");
    let entry = last_entry(old.method_id).await.data_json();
    assert_eq!(entry["changed"], json!(["code_id", "number"]));
    assert_eq!(entry["code"]["content"], json!(content));

    let later = sell_by(&app, &p, now.id, Some("0012345678902")).await;
    assert_eq!(
        account_of(&app, &p, &now, &before).await,
        json!({ "number": "0917 555 0199" })
    );
    assert_eq!(account_of(&app, &p, &now, &later).await["end"], "8765");
}

#[laravel::test]
async fn f015_as6_5_a_name_or_number_that_is_wrong_is_refused_at_its_field(app: Application) {
    let p = pos().await;
    let stored = count("payment_method_versions").await;
    let form = |name: &'static str, number: String| {
        [
            ("name", name.to_owned()),
            ("number", number),
            ("asks_reference", "1".to_owned()),
        ]
    };
    async fn sent(app: &Application, p: &Pos, form: [(&str, String); 3]) -> AssertablePage {
        let form = form.each_ref().map(|(field, typed)| (*field, &**typed));
        add(app, p, &form).await
    }
    sent(&app, &p, form("", "0917 555 0199".into()))
        .await
        .has("errors.name")
        .missing("errors.number");
    sent(&app, &p, form("Card", "  ".into()))
        .await
        .equals("errors.number", "Type the number.")
        .missing("errors.name");
    sent(&app, &p, form("", String::new()))
        .await
        .has("errors.name")
        .has("errors.number");

    let spaced = format!("1{}2345", " ".repeat(56));
    for wrong in [
        "123",
        &"1".repeat(31),
        &spaced,
        "0917 555 O123",
        "0917-555-0123-",
        "-0917 555 0123",
        "+ 63 917 555 0123",
        "0917+5550123",
        "0917\t5550123",
        "٠٩١٧٥٥٥",
    ] {
        sent(&app, &p, form("Card", wrong.to_owned()))
            .await
            .equals("errors._code", "bad_number")
            .equals("errors.number", BAD)
            .missing("errors.name");
        change(&app, &p, &p.gcash, &[("number", wrong)])
            .await
            .equals("errors.number", BAD);
    }
    change(&app, &p, &p.gcash, &[("number", " ")])
        .await
        .has("errors.number");
    assert_eq!(count("payment_method_versions").await, stored);

    let longest = format!("1{}234", " ".repeat(56));
    for (name, number) in [
        ("Card", "+63 917-555-0123"),
        ("Bank", &*"1".repeat(30)),
        ("Shop", "1234"),
        ("Long", &*longest),
    ] {
        let method = add_number(&app, &p, name, number).await;
        assert_eq!(method.number.as_deref(), Some(number));
    }
}

#[laravel::test]
async fn f015_as6_7_old_sales_keep_the_number_they_were_made_with(app: Application) {
    let p = pos().await;
    let old = add_number(&app, &p, "Card", "0917 555 0199").await;
    let before = sell_by(&app, &p, old.id, Some(REFERENCE)).await;
    change(&app, &p, &old, &[("number", "0917 555 0200")])
        .await
        .flash("success", "Card saved.")
        .first("methods", |m| m.equals("number", "0917 555 0200").etc());

    let new = current(&p, "Card").await;
    let later = sell_by(&app, &p, new.id, Some("0012345678902")).await;
    for (sale, number) in [(&before, "0917 555 0199"), (&later, "0917 555 0200")] {
        let shown = account_of(&app, &p, &new, sale).await;
        assert_eq!(shown, json!({ "number": number }));
    }

    let entry = last_entry(old.method_id).await.data_json();
    assert_eq!(entry["number"], "0917 555 0200");
    assert_eq!(entry["changed"], json!(["number"]));
    let old = PaymentMethodVersion::find_or_fail(old.id).await.unwrap();
    assert_eq!(
        sales_ledger::method_data(&old, None)["number"],
        "0917 555 0199"
    );
}

#[laravel::test]
async fn f015_a_method_has_a_code_or_a_number_but_not_both(app: Application) {
    let p = pos().await;
    let content = example(BPI).content;
    let form = [
        ("name", "Bank"),
        ("number", "0917 555 0199"),
        ("content", &content),
        ("asks_reference", "1"),
    ];
    add(&app, &p, &form).await.has("errors.number");
    assert_eq!(count("payment_method_versions").await, 1);
    assert_eq!(count("payment_codes").await, 0);

    let coded = add_code(&app, &p, "Bank", &content).await;
    change(&app, &p, &coded, &[("number", "0917 555 0199")])
        .await
        .has("errors.number");
    assert_eq!(current(&p, "Bank").await.id, coded.id);
}

#[laravel::test]
async fn f015_sc011_the_number_shown_everywhere_is_the_typed_one(app: Application) {
    let kit = kit().await;
    let p = &kit.pos;
    let typed = "+63 917-555-0123";
    let card = add_number(&app, p, "Card", typed).await;
    assert_eq!(row(&app, p, "Card").await["number"], typed);

    let page = app.get(p.counter()).acting_as(&p.owner).await;
    page.assert_inertia().first("methods", |m| {
        m.equals("version_id", card.id)
            .equals("number", typed)
            .equals("code", Value::Null)
            .etc()
    });

    let token = kit.session(&p.ana).await;
    let response = api_get(&app, "/payment-methods", &token).await;
    response.assert_ok();
    let sent = response.json();
    assert_eq!(sent["methods"][0]["number"], typed);
    assert_eq!(sent["methods"][0].get("code"), None);
}
