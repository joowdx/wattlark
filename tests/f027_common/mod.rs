//! The 027 fixture (T004): the tablet's shop with supplies, a wash, a service and the package Full.
//! Built on that of 025.
#![allow(dead_code, unused_imports)]

#[path = "../f025_common/mod.rs"]
pub mod f025;

use f018::f014::f010::f003::ledger::{audit_catalogue, audit_stock, run};
pub use f025::f018;
pub use f025::f024::assert_checked as assert_history_agrees;

use app::models::{CatalogueItem, StockEntry, VoidRequest};
use app::services::clock::Clock;
use app::support::fake::ManualClock;
use app::support::now_ms;
pub use f018::f014::f010::f003::{count, line_error};
pub use f018::f014::f010::{api_get, refused, stored};
pub use f018::f014::f013::sign_in;
pub use f018::f014::{Kit, MINUTE, Signed, hour, key, opening, outcomes, owner_page};
pub use f018::{choice, holds, in_cash, line, package, part};
use laravel::db;
use laravel::inertia::AssertablePage;
use laravel::str::Uuid;
use laravel::testing::prelude::*;
pub use serde_json::{Value, json};
use std::sync::Arc;

pub struct Store {
    pub kit: Kit,
    pub ana: Signed,
    /// 40 minutes ago. Ana's shift is open since then, as record 1.
    pub from: i64,
    /// 24 sachets at 15.
    pub ariel: CatalogueItem,
    /// 42 sachets at 10.
    pub surf: CatalogueItem,
    /// 5,500 ml at 1. Not sold from T021 on, see [`Store::not_sold`].
    pub cleaner: CatalogueItem,
    /// 100 ml at 1.
    pub repellent: CatalogueItem,
    /// Shoe Cleaning at 200.
    pub shoes: CatalogueItem,
}

pub async fn store(app: &Application) -> Store {
    let (kit, ana, from) = hour(app).await;
    let store = filled(app, kit, ana, from).await;
    // What the owner sets from here on is of now, after what the tablet kept.
    app.swap_as(Arc::new(ManualClock::new(now_ms())) as Arc<dyn Clock>);
    store
}

/// [`store`] by the real clock, which the owner's pages go by too: the shift is open since now.
pub async fn store_now(app: &Application) -> Store {
    let kit = f018::f014::f010::kit().await;
    let ana = sign_in(app, "ana").await;
    filled(app, kit, ana, now_ms()).await
}

async fn filled(app: &Application, kit: Kit, ana: Signed, from: i64) -> Store {
    let open = ana.record(1, "shift_open", from, opening());
    assert_eq!(outcomes(app, &[open]).await, ["stored"]);
    // What the factories made has no entry in the history yet.
    audit_catalogue(&kit.pos.owner, &kit.pos.shop).await;
    audit_stock(&kit.pos.owner, &kit.pos.shop).await;
    Store {
        ariel: product(app, &kit, "Ariel", "sachet", 24, "15").await,
        surf: product(app, &kit, "Surf", "sachet", 42, "10").await,
        cleaner: product(app, &kit, "Shoe Cleaner", "ml", 5_500, "1").await,
        repellent: product(app, &kit, "Repellent Spray", "ml", 100, "1").await,
        shoes: added(
            app,
            &kit,
            json!({ "name": "Shoe Cleaning", "kind": "service", "price": "200" }),
        )
        .await,
        kit,
        ana,
        from,
    }
}

async fn product(
    app: &Application,
    kit: &Kit,
    name: &str,
    unit: &str,
    opening: i64,
    price: &str,
) -> CatalogueItem {
    let body = json!({
        "name": name, "kind": "product", "unit": unit, "opening": opening, "price": price,
    });
    added(app, kit, body).await
}

/// The item that the owner adds with `body`.
pub async fn added(app: &Application, kit: &Kit, body: Value) -> CatalogueItem {
    let page = add(app, kit, &body).await;
    assert!(page.prop("errors").is_none_or(no_errors), "{body}");
    named(body["name"].as_str().unwrap()).await
}

fn no_errors(errors: &Value) -> bool {
    errors.as_object().is_none_or(|errors| errors.is_empty())
}

/// The page after the owner adds an item with `body`.
pub async fn add(app: &Application, kit: &Kit, body: &Value) -> AssertablePage {
    let list = kit.pos.path("/prices");
    let answer = app.post(&list).acting_as(&kit.pos.owner).from(&list);
    let answer = answer.json(body).header("accept", "text/html");
    answer.follow_redirects().await.assert_inertia()
}

/// The item called `name` that is on the price list.
pub async fn named(name: &str) -> CatalogueItem {
    let item = CatalogueItem::query()
        .filter(CatalogueItem::name.eq(name))
        .filter(CatalogueItem::dropped_ms.is_null());
    item.first_or_fail().await.unwrap()
}

/// `amount` of `product`, as an item says that it uses it.
pub fn uses(product: &CatalogueItem, amount: i64) -> Value {
    json!({ "item_id": product.id, "amount": amount })
}

/// `product` is not used in `part` of a package.
pub fn left_out(part: &CatalogueItem, product: &CatalogueItem) -> Value {
    json!({ "part": part.id, "item_id": product.id })
}

impl Store {
    pub fn wash(&self) -> &CatalogueItem {
        &self.kit.pos.wash
    }

    /// The page after the owner saves `body` on `item`.
    pub async fn save(
        &self,
        app: &Application,
        item: &CatalogueItem,
        body: Value,
    ) -> AssertablePage {
        let answer = app
            .patch(format!("/items/{}", item.id))
            .acting_as(&self.kit.pos.owner);
        let answer = answer.from(&self.kit.pos.path("/prices"));
        let answer = answer.json(&body).header("accept", "text/html");
        answer.follow_redirects().await.assert_inertia()
    }

    /// [`Store::save`] that the server took.
    pub async fn saved(&self, app: &Application, item: &CatalogueItem, body: Value) {
        let page = self.save(app, item, body.clone()).await;
        assert!(page.prop("errors").is_none_or(no_errors), "{body}");
    }

    /// The message beside `field` after `body` is refused.
    pub async fn said(
        &self,
        app: &Application,
        item: &CatalogueItem,
        body: Value,
        field: &str,
    ) -> String {
        let page = self.save(app, item, body.clone()).await;
        line_error(&page, field).unwrap_or_else(|| panic!("nothing beside {field}: {body}"))
    }

    /// A wash uses 1 Ariel.
    pub async fn wash_uses_ariel(&self, app: &Application) {
        let uses = json!({ "uses": [uses(&self.ariel, 1)] });
        self.saved(app, self.wash(), uses).await;
    }

    /// Moves every use that was set by now back to the start of the hour, before Ana's sales.
    pub async fn used_since_the_start(&self) {
        let of = "FROM sqlite_schema WHERE type = 'trigger' AND tbl_name = 'use_sets'
             AND sql LIKE '%BEFORE UPDATE%'";
        let trigger = one(&format!("SELECT sql {of}")).await;
        let name = one(&format!("SELECT name {of}")).await;
        let moved = format!("UPDATE use_sets SET from_ms = {}", self.from - MINUTE);
        // The table refuses updates: the trigger is away only here.
        for sql in [format!("DROP TRIGGER {name}"), moved, trigger] {
            run(&sql).await.unwrap();
        }
    }

    /// `item` as Prices has it.
    pub async fn on_prices(&self, app: &Application, item: &CatalogueItem) -> Value {
        let page = owner_page(app, &self.kit, "prices").await.assert_inertia();
        let items = page.prop("items").unwrap().as_array().unwrap();
        items
            .iter()
            .find(|i| i["id"] == json!(item.id))
            .unwrap()
            .clone()
    }

    /// `item` as the tablet gets it, or null when it does not.
    pub async fn in_catalogue(&self, app: &Application, item: &CatalogueItem) -> Value {
        let answer = api_get(app, "/catalogue", &self.ana.token).await;
        answer.assert_ok();
        let body = answer.json();
        let mut items = body["items"].as_array().unwrap().iter();
        let found = items.find(|i| i["id"] == json!(item.id));
        found.cloned().unwrap_or_default()
    }

    /// The owner's page of `product` in the stock.
    pub async fn stock_page(&self, app: &Application, product: &CatalogueItem) -> AssertablePage {
        let page = app
            .get(format!("/items/{}/stock", product.id))
            .acting_as(&self.kit.pos.owner);
        page.await.assert_inertia()
    }

    /// A sale of `lines` in cash that Ana waits for.
    pub async fn sells(&self, app: &Application, lines: &[Value]) -> Value {
        stored(app, &self.ana.token, "sale", self.sale(lines)).await
    }

    /// [`Store::sells`] that is refused with `code`.
    pub async fn cannot_sell(&self, app: &Application, lines: &[Value], code: &str) -> Value {
        refused(app, &self.ana.token, "sale", self.sale(lines), code).await
    }

    /// Record `seq`, a sale of `lines` that the tablet kept while it had no connection.
    pub fn waited(&self, seq: i64, minute: i64, lines: &[Value]) -> Value {
        let mut sale = self.sale(lines);
        let wash = json!(self.wash().id);
        let to_do = |line: &Value| line["item_id"] == wash || line["parts"].is_array();
        if lines.iter().any(to_do) {
            sale["order_number"] = json!(seq);
        }
        let made = self.from + minute * MINUTE;
        self.ana.record(seq, "sale", made, sale)
    }

    pub fn sale(&self, lines: &[Value]) -> Value {
        let mut sale = in_cash(lines);
        sale["shift"] = json!({ "key": key(1) });
        sale
    }

    /// Ana asks for a void of `sale`, and the owner decides on it.
    pub async fn void(&self, app: &Application, sale: &Value, outcome: &str) {
        let asked = json!({ "sale": { "id": sale["id"] }, "reason": "Wrong item" });
        stored(app, &self.ana.token, "void_request", asked).await;
        let sale: Uuid = sale["id"].as_str().unwrap().parse().unwrap();
        let request = VoidRequest::query().filter(VoidRequest::sale_id.eq(sale));
        let request = request.first_or_fail().await.unwrap();
        app.post(format!("/voids/{}/decision", request.id))
            .acting_as(&self.kit.pos.owner)
            .form([("outcome", outcome)])
            .await
            .assert_redirect();
    }

    /// Ana's `kind` of stock entry of `product`: `stock_in`, `write_off` or `count`.
    pub async fn stock(&self, app: &Application, kind: &str, product: &CatalogueItem, units: i64) {
        let line = match kind {
            "count" => json!({ "item_id": product.id, "counted": units }),
            "write_off" => json!({
                "item_id": product.id, "quantity": units, "reason": "damaged",
            }),
            _ => json!({ "item_id": product.id, "quantity": units }),
        };
        let body = json!({ "type": kind, "lines": [line] });
        stored(app, &self.ana.token, "stock", body).await;
    }

    /// A wash at the price of the kit.
    pub fn a_wash(&self, quantity: i64) -> Value {
        line(self.wash(), quantity, 6_000, &[])
    }

    pub fn ariel_alone(&self, quantity: i64) -> Value {
        line(&self.ariel, quantity, 1_500, &[])
    }

    /// Full at 180: a wash, a dry and a choice of Ariel or Surf.
    pub async fn full(&self) -> CatalogueItem {
        let parts = vec![
            part(self.wash(), 1),
            part(&self.kit.pos.dry, 1),
            choice("Detergent", 1, &[&self.ariel, &self.surf]),
        ];
        package(&self.kit, "Full", 18_000, parts).await
    }

    /// `quantity` of `full` with `detergent`.
    pub fn fulls(&self, full: &CatalogueItem, quantity: i64, detergent: &CatalogueItem) -> Value {
        let parts = [
            holds(self.wash(), 1),
            holds(&self.kit.pos.dry, 1),
            holds(detergent, 1),
        ];
        line(full, quantity, 18_000, &parts)
    }

    /// Shoe Cleaner and Repellent Spray are Not sold.
    pub async fn not_sold(&self, app: &Application) {
        for supply in [&self.cleaner, &self.repellent] {
            self.saved(app, supply, json!({ "sold": "not_sold" })).await;
        }
    }

    /// Shoe Cleaning comes as Basic, Deep and Premium, at 200, 300 and 400; gives them in that
    /// order. Basic is what it has been until now.
    pub async fn with_types(&self, app: &Application) -> [CatalogueItem; 3] {
        let types = [f025::option("Type", &["Basic", "Deep", "Premium"])];
        let rows = [
            f025::on(&[1], 20_000),
            f025::on(&[2], 30_000),
            f025::on(&[3], 40_000),
        ];
        let body = f025::variants(&types, &rows, &[Some(1)]);
        f025::assert_saved(&f025::put(app, &self.kit, &self.shoes, body).await);
        [
            named("Shoe Cleaning, Basic").await,
            named("Shoe Cleaning, Deep").await,
            named("Shoe Cleaning, Premium").await,
        ]
    }

    /// Prices after the owner saves `uses` in the form of the item with the variant `item`.
    pub async fn put_uses(
        &self,
        app: &Application,
        item: &CatalogueItem,
        uses: Value,
    ) -> AssertablePage {
        let mut body = f025::as_now(&self.kit, item).await;
        body["uses"] = uses;
        f025::put(app, &self.kit, item, body).await
    }
}

/// Of `product`, its own amount for each variant, in the order of the form.
pub fn amounts(product: &CatalogueItem, amounts: impl Into<Value>) -> Value {
    json!({ "item_id": product.id, "amounts": amounts.into() })
}

pub async fn on_hand(product: &CatalogueItem) -> i64 {
    StockEntry::on_hand(product.id).await.unwrap()
}

/// The entries of `product` after its opening, in the order written: type, change and what used it.
pub async fn moved(product: &CatalogueItem) -> Vec<(String, i64, Option<String>)> {
    let kept = one(&format!(
        "SELECT json_group_array(json_array(type, delta, used_by_name) ORDER BY arrived_ms, rowid)
         FROM stock_entries WHERE item_id = '{}' AND type <> 'opening'",
        product.id
    ))
    .await;
    serde_json::from_str(&kept).unwrap()
}

pub fn sold(units: i64) -> (String, i64, Option<String>) {
    ("sold".to_owned(), -units, None)
}

pub fn used(units: i64, by: &str) -> (String, i64, Option<String>) {
    ("used".to_owned(), -units, Some(by.to_owned()))
}

pub fn put_back(units: i64) -> (String, i64, Option<String>) {
    ("voided_back".to_owned(), units, None)
}

/// The one text that `sql` gives.
pub async fn one(sql: &str) -> String {
    let connection = db::default_connection().unwrap();
    let query = connection.query(db::sqlx::AssertSqlSafe(sql.to_owned()));
    query.scalar::<String>().await.unwrap().unwrap()
}
