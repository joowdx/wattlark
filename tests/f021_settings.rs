//! 021 US1: what an item asks for when it is sold, and whether it is followed in the queue: how
//! each kind starts, what is refused, and what the page, the app and the history say of it.

#[path = "f010_common/mod.rs"]
mod f010;
mod f016_common;

use app::models::{Asks, CatalogueItem};
use f016_common::{Fx, form, fx, with};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn asked(of: &Value) -> Value {
    json!([of["asks_photo"], of["asks_name"], of["tracked"]])
}

async fn added(app: &Application, kind: &str, sent: &[(&str, &str)]) -> (Fx, Value) {
    let fx = fx().await;
    fx.add(app, with(form("New", kind), sent)).await;
    let row = fx.row(app, "New").await;
    (fx, row)
}

#[laravel::test]
async fn f021_as1_1_a_new_service_asks_for_nothing_until_it_is_told_to(app: Application) {
    let (_, row) = added(&app, "service", &[]).await;
    assert_eq!(asked(&row), json!(["no", "no", false]));
    let sent = [
        ("asks_photo", "required"),
        ("asks_name", "optional"),
        ("tracked", "1"),
    ];
    let (_, row) = added(&app, "service", &sent).await;
    assert_eq!(asked(&row), json!(["required", "optional", true]));
}

#[laravel::test]
async fn f021_as1_2_a_wash_and_a_dry_start_with_an_optional_name(app: Application) {
    for kind in ["washer", "dryer"] {
        let (_, row) = added(&app, kind, &[]).await;
        assert_eq!(asked(&row), json!(["no", "optional", false]), "{kind}");
        let sent = [("asks_photo", "optional"), ("asks_name", "no")];
        let (_, row) = added(&app, kind, &sent).await;
        assert_eq!(asked(&row), json!(["optional", "no", false]), "{kind}");
    }
}

#[laravel::test]
async fn f021_as1_7_only_a_service_is_tracked_and_a_new_one_is_not(app: Application) {
    let (fx, row) = added(&app, "service", &[]).await;
    assert_eq!(row["tracked"], false);
    let item = fx.item("New").await;
    fx.change(&app, item.id, &[("tracked", "1")]).await;
    assert_eq!(fx.row(&app, "New").await["tracked"], true);
}

#[laravel::test]
async fn f021_as1_3_what_a_kind_cannot_ask_for_is_refused_and_nothing_is_saved(app: Application) {
    const PRODUCT: &str = "Nothing is asked for a product.";
    const PACKAGE: &str = "A package asks for what its items ask for.";
    const LAUNDRY: &str = "A wash or a dry is always in the Queue.";
    let fx = fx().await;
    let refused = [
        ("product", "asks_photo", "optional", PRODUCT),
        ("product", "asks_name", "required", PRODUCT),
        ("product", "tracked", "1", PRODUCT),
        ("package", "asks_photo", "required", PACKAGE),
        ("package", "asks_name", "no", PACKAGE),
        ("package", "tracked", "1", PACKAGE),
        ("washer", "tracked", "1", LAUNDRY),
        ("dryer", "tracked", "1", LAUNDRY),
    ];
    for (kind, field, sent, says) in refused {
        let page = fx
            .add(&app, with(form("New", kind), &[(field, sent)]))
            .await;
        page.assert_inertia()
            .equals(&format!("errors.{field}"), says);
        let saved = CatalogueItem::query().get().await.unwrap();
        assert!(saved.is_empty(), "{kind} {field}");
    }

    fx.add(&app, form("Soap", "product")).await;
    let soap = fx.item("Soap").await;
    let page = fx
        .change(&app, soap.id, &[("asks_photo", "required")])
        .await;
    page.assert_inertia().equals("errors.asks_photo", PRODUCT);
    let row = fx.row(&app, "Soap").await;
    assert_eq!(asked(&row), json!(["no", "no", false]));

    let sent = with(form("New", "service"), &[("asks_photo", "sometimes")]);
    let page = fx.add(&app, sent).await.assert_inertia();
    assert!(page.prop("errors.asks_photo").is_some());
}

#[laravel::test]
async fn f021_as1_4_a_change_is_saved_and_the_history_says_from_what_to_what(app: Application) {
    let (fx, _) = added(&app, "service", &[]).await;
    let item = fx.item("New").await;
    let sent = [
        ("asks_photo", "required"),
        ("asks_name", "optional"),
        ("tracked", "1"),
    ];
    fx.change(&app, item.id, &sent).await;
    let row = fx.row(&app, "New").await;
    assert_eq!(asked(&row), json!(["required", "optional", true]));
    let page = fx.page(&app, "/system").await;
    let newest = &page.prop("history").unwrap()[0];
    let what = newest["what"].as_str().unwrap();
    let said = " changed — name on the bag from Don't ask to Optional; \
                photo from Don't ask to Required; now tracked in the Queue";
    assert!(what.ends_with(said), "{what}");
    assert_eq!(newest["who"], fx.owner.username.as_str());
    assert!(newest["ts_ms"].as_i64().unwrap() > 0);

    // What is not sent stays, and what stays is not in the history.
    fx.change(
        &app,
        item.id,
        &[("asks_name", "optional"), ("tracked", "0")],
    )
    .await;
    let row = fx.row(&app, "New").await;
    assert_eq!(asked(&row), json!(["required", "optional", false]));
    let what = fx.history(&app).await.remove(0);
    let said = " changed — no longer tracked in the Queue";
    assert!(what.ends_with(said), "{what}");

    let entries = fx.history(&app).await.len();
    fx.change(
        &app,
        item.id,
        &[("name", "New"), ("asks_photo", "required")],
    )
    .await;
    assert_eq!(fx.history(&app).await.len(), entries);
}

#[laravel::test]
async fn f021_as1_4_the_history_says_what_a_new_item_asks_for(app: Application) {
    let sent = [("asks_photo", "required"), ("tracked", "1")];
    let (fx, _) = added(&app, "service", &sent).await;
    let what = fx.history(&app).await.remove(0);
    assert!(what.contains("photo: Required; "), "{what}");
    assert!(what.contains("tracked in the Queue"), "{what}");
    assert!(!what.contains("name on the bag"), "{what}");
}

#[laravel::test]
async fn f021_as1_4_an_attendant_cannot_change_a_setting(app: Application) {
    let kit = f010::kit().await;
    app.patch(format!("/items/{}", kit.service.id))
        .acting_as(&kit.pos.ana)
        .form([("asks_photo", "required")])
        .await
        .assert_status(403);
    let kept = CatalogueItem::find_or_fail(kit.service.id).await.unwrap();
    assert_eq!(kept.asks_photo, Asks::No);
}

#[laravel::test]
async fn f021_as1_4_the_app_gets_the_settings_with_the_price_list(app: Application) {
    let kit = f010::kit().await;
    let token = f010::sign_in(&app, "ana").await;
    let sent = [("asks_photo", "optional"), ("tracked", "1")];
    let name = [("asks_name", "optional")];
    for (item, sent) in [(&kit.service, &sent[..]), (&kit.pos.wash, &name[..])] {
        app.patch(format!("/items/{}", item.id))
            .acting_as(&kit.pos.owner)
            .form(sent.to_vec())
            .await
            .assert_redirect();
    }
    let list = f010::api_get(&app, "/catalogue", &token).await.json();
    let of = |id| {
        let items = list["items"].as_array().unwrap();
        asked(items.iter().find(|i| i["id"] == json!(id)).unwrap())
    };
    assert_eq!(of(kit.service.id), json!(["optional", "no", true]));
    assert_eq!(of(kit.product.id), json!(["no", "no", false]));
    assert_eq!(of(kit.pos.wash.id), json!(["no", "optional", false]));
}
