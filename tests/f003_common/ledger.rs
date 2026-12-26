//! A shop with one sale and a rejected void, each audited, and raw SQL past the models (003
//! AS3-9, SC-003).

use app::models::{
    AuditAction, AuditEntity, AuditEntry, CatalogueItem, ChainStatus, ItemKind, ItemPrice,
    LineSpec, NewAuditEntry, Outcome, PaymentMethodVersion, Sale, Shift, Shop, StockEntry, User,
    VoidDecision, VoidRequest,
};
use app::services::{AuditGate, sales_ledger, stock_ledger};
use laravel::db;
use laravel::model::create;
use serde_json::Value;

pub struct Kit {
    pub owner: User,
    pub shift: Shift,
    pub sale: Sale,
    pub request: VoidRequest,
}

pub async fn record(
    owner: &User,
    shop: &Shop,
    entity: AuditEntity,
    id: laravel::str::Uuid,
    action: AuditAction,
    data: Value,
) {
    AuditEntry::append(NewAuditEntry {
        actor: Some(owner.id),
        shop: Some(shop.id),
        entity,
        entity_id: id,
        action,
        data,
    })
    .await
    .unwrap();
}

/// Gives every price and method of `shop`, as the factories stored them, the entry that adding it
/// would have written.
pub async fn audit_catalogue(owner: &User, shop: &Shop) {
    let prices = ItemPrice::query().filter(ItemPrice::shop_id.eq(shop.id));
    for price in prices.get().await.unwrap() {
        let (data, act) = (sales_ledger::price_data(&price), AuditAction::Create);
        record(owner, shop, AuditEntity::Item, price.item_id, act, data).await;
    }
    let methods = PaymentMethodVersion::query().filter(PaymentMethodVersion::shop_id.eq(shop.id));
    for method in methods.get().await.unwrap() {
        let (data, act) = (
            sales_ledger::method_data(&method, None),
            AuditAction::Create,
        );
        let entity = AuditEntity::PaymentMethod;
        record(owner, shop, entity, method.method_id, act, data).await;
    }
}

/// Gives every stock entry of `shop`, as the factories stored them, the entry of the history that
/// recording it would have written.
pub async fn audit_stock(owner: &User, shop: &Shop) {
    let entries = StockEntry::query().filter(StockEntry::shop_id.eq(shop.id));
    for entry in entries.get().await.unwrap() {
        let (data, act) = (stock_ledger::stock_data(&entry), AuditAction::Create);
        record(owner, shop, AuditEntity::Stock, entry.id, act, data).await;
    }
}

/// A shop with a priced item, an open shift and one sale, each with its audit entry; plus a
/// rejected void request on the sale.
pub async fn kit() -> Kit {
    let owner = User::factory().create().await.unwrap();
    let shop = Shop::factory().create().await.unwrap();
    let item = CatalogueItem::factory()
        .recycle(&shop)
        .priced(1_500, owner.id)
        .create()
        .await
        .unwrap();
    let price = item.current_price().await.unwrap().unwrap();
    let data = sales_ledger::price_data(&price);
    record(
        &owner,
        &shop,
        AuditEntity::Item,
        item.id,
        AuditAction::Create,
        data,
    )
    .await;

    let shift = Shift::factory()
        .recycle(&shop)
        .recycle(&owner)
        .create()
        .await
        .unwrap();
    let data = sales_ledger::shift_open_data(&shift);
    record(
        &owner,
        &shop,
        AuditEntity::Shift,
        shift.id,
        AuditAction::Open,
        data,
    )
    .await;

    let line = LineSpec {
        item_id: item.id,
        item_name: item.name.clone(),
        item_kind: ItemKind::Service,
        quantity: 2,
        unit_price_minor: 1_500,
    };
    let sale = Sale::factory()
        .recycle(&shop)
        .recycle(&shift)
        .recycle(&owner)
        .lines(vec![line])
        .create()
        .await
        .unwrap();
    let data = sales_ledger::sale_data(&sale, &sale.lines().await.unwrap(), &[], &[], &[]);
    record(
        &owner,
        &shop,
        AuditEntity::Sale,
        sale.id,
        AuditAction::Record,
        data,
    )
    .await;

    let now = app::support::now_ms();
    let request = create!(VoidRequest {
        shop_id: shop.id,
        sale_id: sale.id,
        reason: "Rang it twice",
        requested_by: owner.id,
        ts_ms: now,
        arrived_ms: now,
        time_certain: true,
    })
    .await
    .unwrap();
    let data = sales_ledger::void_request_data(&request);
    record(
        &owner,
        &shop,
        AuditEntity::Void,
        request.id,
        AuditAction::Request,
        data,
    )
    .await;
    let decision = create!(VoidDecision {
        shop_id: shop.id,
        request_id: request.id,
        outcome: Outcome::Reject,
        decided_by: owner.id,
        ts_ms: now,
    })
    .await
    .unwrap();
    let data = sales_ledger::void_decision_data(&decision);
    record(
        &owner,
        &shop,
        AuditEntity::Void,
        decision.id,
        AuditAction::Reject,
        data,
    )
    .await;

    let gate = AuditGate::new(true);
    assert!(matches!(
        gate.verify().await.unwrap(),
        ChainStatus::Intact { .. }
    ));
    Kit {
        owner,
        shift,
        sale,
        request,
    }
}

pub async fn run(sql: &str) -> Result<u64, String> {
    db::default_connection()
        .unwrap()
        .query(db::sqlx::AssertSqlSafe(sql.to_owned()))
        .update()
        .await
        .map_err(|e| e.to_string())
}

pub async fn refused(sql: &str) {
    assert!(run(sql).await.is_err(), "the database accepted: {sql}");
}
