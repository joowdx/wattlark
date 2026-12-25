//! 021 US3 over `POST /records`: the name on the bag by what the tablet asked for when it sold,
//! whatever the owner has set since.

mod f021_common;

use app::actions::catalogue_items::ItemChanges;
use app::actions::item_asks::AskedChanges;
use app::models::{Asks, Order, PhoneRecord, SaleLine, SaleLinePart, SaleName};
use f021_common::f018::f014::f010::f003::{count, last_sale};
use f021_common::f018::f014::f013::ask;
use f021_common::f018::f014::*;
use f021_common::f018::*;
use f021_common::{Services, asking, services};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// Ana's open shift in the shop with services.
struct Shoes {
    kit: Kit,
    ana: Signed,
    sells: Services,
    from: i64,
}

async fn shoes(app: &Application) -> Shoes {
    let (kit, ana, from) = hour(app).await;
    let sells = services(&kit).await;
    let open = ana.record(1, "shift_open", from, opening());
    assert_eq!(outcomes(app, &[open]).await, ["stored"]);
    Shoes {
        kit,
        ana,
        sells,
        from,
    }
}

impl Shoes {
    /// Record `seq`, a sale of `lines` in cash with a customer's name or none.
    fn sale(&self, seq: i64, lines: &[Value], name: Option<&str>) -> Value {
        let mut sale = in_cash(lines);
        sale["shift"] = json!({ "key": key(1) });
        let mut record = self.ana.record(seq, "sale", self.from + seq * MINUTE, sale);
        if let Some(name) = name {
            record["name"] = json!(name);
        }
        record
    }

    /// One Shoe cleaning that asked for a name as `name` says.
    fn shoes(&self, name: &str) -> Value {
        asking(line(&self.sells.shoes, 1, 25_000, &[]), "no", name, false)
    }

    /// One Fresh pair whose Shoe cleaning asked for a name as `name` says.
    fn pair(&self, name: &str) -> Value {
        let parts = [
            asking(holds(&self.sells.shoes, 1), "no", name, false),
            holds(&self.kit.pos.detergent, 1),
        ];
        line(&self.sells.package, 1, 30_000, &parts)
    }

    /// Sends `record` while Ana waits, and gives the one result.
    async fn answer(&self, app: &Application, record: &Value) -> Value {
        let response = ask(app, &self.ana.token, record).await;
        response.assert_ok();
        response.json()["results"][0].clone()
    }
}

async fn held(seq: i64) -> PhoneRecord {
    let record = PhoneRecord::query().filter(PhoneRecord::seq.eq(seq));
    record.first_or_fail().await.unwrap()
}

/// The name kept for the sale made last.
async fn kept() -> Option<String> {
    let named = SaleName::find(last_sale().await.id).await.unwrap();
    named.map(|n| n.name)
}

#[laravel::test]
async fn f021_as3_1_a_required_name_must_be_there(app: Application) {
    let f = shoes(&app).await;
    for name in [None, Some("   ")] {
        let answer = f
            .answer(&app, &f.sale(2, &[f.shoes("required")], name))
            .await;
        assert_eq!(answer["result"], "refused", "{answer}");
        assert_eq!(answer["body"]["code"], "name_needed", "{answer}");
        assert!(answer["body"]["errors"]["name"].is_array(), "{answer}");
    }
    assert_eq!(count("sales").await, 0);

    let answer = f
        .answer(&app, &f.sale(2, &[f.shoes("required")], Some(" Ana ")))
        .await;
    assert_eq!(answer["result"], "stored", "{answer}");
    assert_eq!(kept().await.as_deref(), Some("Ana"));
}

#[laravel::test]
async fn f021_as3_1_a_sale_that_waited_without_its_name_is_held(app: Application) {
    let f = shoes(&app).await;
    let sent = [f.sale(2, &[f.shoes("required")], None)];
    assert_eq!(outcomes(&app, &sent).await, ["cannot_store"]);
    assert_eq!(count("sales").await, 0);

    // The owner takes it as it is.
    app.post(format!("/held/{}/decision", held(2).await.id))
        .acting_as(&f.kit.pos.owner)
        .from(&f.kit.pos.path("/held"))
        .form([("outcome", "accept"), ("reason", "Asked ana")])
        .follow_redirects()
        .await;
    assert_eq!(count("sales").await, 1);
    assert_eq!(kept().await, None);
}

#[laravel::test]
async fn f021_as3_2_an_optional_name_may_be_empty(app: Application) {
    let f = shoes(&app).await;
    let sent = [
        f.sale(2, &[f.shoes("optional")], None),
        f.sale(3, &[f.shoes("optional")], Some("  ")),
    ];
    assert_eq!(outcomes(&app, &sent).await, ["stored"; 2]);
    assert_eq!(count("sale_names").await, 0);
}

#[laravel::test]
async fn f021_as3_3_a_name_nobody_asked_for_is_not_needed_and_is_kept(app: Application) {
    let f = shoes(&app).await;
    let without = f.sale(2, &[f.shoes("no")], None);
    assert_eq!(outcomes(&app, &[without]).await, ["stored"]);
    assert_eq!(kept().await, None);

    let with = f.sale(3, &[f.shoes("no")], Some("Ana"));
    assert_eq!(outcomes(&app, &[with]).await, ["stored"]);
    assert_eq!(kept().await.as_deref(), Some("Ana"));
    let order = Order::of_sale(last_sale().await.id).await.unwrap();
    assert!(order.is_none(), "it makes no order");
    assert_history_agrees().await;
}

#[laravel::test]
async fn f021_as3_4_the_strictest_line_or_part_decides(app: Application) {
    let f = shoes(&app).await;
    let ironing = |name| {
        let line = line(&f.sells.ironing, 1, 5_000, &[]);
        asking(line, "no", name, false)
    };
    let without = [
        f.sale(2, &[ironing("optional"), f.shoes("required")], None),
        f.sale(3, &[ironing("no"), f.pair("required")], None),
        f.sale(4, &[ironing("no"), f.pair("optional")], None),
    ];
    let outcomes = outcomes(&app, &without).await;
    assert_eq!(outcomes, ["cannot_store", "cannot_store", "stored"]);
}

#[laravel::test]
async fn f021_fr020_a_sale_is_judged_by_what_the_tablet_asked_for(app: Application) {
    let f = shoes(&app).await;
    let asked = AskedChanges {
        name: Some(Asks::Required),
        tracked: Some(true),
        ..AskedChanges::default()
    };
    let changes = ItemChanges {
        asked,
        ..ItemChanges::default()
    };
    change(&f.kit, &f.sells.shoes, changes).await;

    // Sold by settings from before, and one that says nothing of them.
    let silent = line(&f.sells.shoes, 1, 25_000, &[]);
    let sent = [
        f.sale(2, &[f.shoes("no")], None),
        f.sale(3, &[silent], None),
    ];
    assert_eq!(outcomes(&app, &sent).await, ["stored"; 2]);
    let lines = SaleLine::query().get().await.unwrap();
    assert!(lines.iter().all(|line| !line.tracked));
}

#[laravel::test]
async fn f021_fr020_the_sale_keeps_what_was_tracked(app: Application) {
    let f = shoes(&app).await;
    let mut pair = f.pair("no");
    pair["parts"][0]["tracked"] = json!(true);
    assert_eq!(
        outcomes(&app, &[f.sale(2, &[pair], None)]).await,
        ["stored"]
    );

    let sale = last_sale().await;
    let lines = SaleLine::query().filter(SaleLine::sale_id.eq(sale.id));
    let lines = lines.get().await.unwrap();
    assert!(!lines[0].tracked, "the parts of a package have it");
    let parts = SaleLinePart::of(&lines).await.unwrap();
    assert_eq!(
        parts.iter().map(|p| p.tracked).collect::<Vec<_>>(),
        [true, false]
    );
    assert_history_agrees().await;
}

#[laravel::test]
async fn f021_fr003_only_a_service_is_tracked(app: Application) {
    let f = shoes(&app).await;
    let wash = asking(line(&f.kit.pos.wash, 1, 6_000, &[]), "no", "optional", true);
    let sachet = line(&f.kit.product, 1, 1_500, &[]);
    let package = asking(f.pair("no"), "no", "required", false);
    for (no, bad) in [wash, asking(sachet, "no", "optional", false), package]
        .into_iter()
        .enumerate()
    {
        let mut sale = f.sale(2, &[bad], Some("Ana"));
        if no == 0 {
            sale["data"]["order_number"] = json!(1);
        }
        let answer = f.answer(&app, &sale).await;
        assert_eq!(answer["result"], "refused", "{answer}");
        assert_eq!(answer["body"]["code"], "invalid", "{answer}");
    }
    assert_eq!(count("sales").await, 0);
}

#[laravel::test]
async fn f021_fr020_an_app_from_before_the_settings_must_update(app: Application) {
    let f = shoes(&app).await;
    let response = app
        .post("/api/attendant/v1/records")
        .header("x-wattlark-app", "7")
        .token(&f.ana.token)
        .json(json!({ "attended": false, "records": [] }))
        .await;
    response.assert_status(426);
    response.assert_json_path("code", json!("app_outdated"));
}
