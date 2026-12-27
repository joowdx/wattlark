//! 013 data-model.md "Change history": what a tablet sent is in the history with its tablet, its
//! attendant and both times, and a change made past the triggers is found.

use crate::f003_common;

use app::actions::places::Place;
use app::actions::sale_payments::NewPayment;
use app::actions::sales::{self, NewLine, NewSale};
use app::actions::{Made, RecordId, shift_closings, shifts, void_requests};
use app::models::{
    AuditAction, AuditEntity, AuditEntry, CatalogueItem, ChainStatus, HeldDecision, HeldReason,
    NewAuditEntry, Phone, PhoneRecord, PhoneSignIn, RecordKind, Sale, Shop, User,
};
use app::services::{AuditGate, phone_ledger, sales_ledger};
use app::support::{Money, now_ms};
use f003_common::ledger::{record, run};
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const LATE_MS: i64 = 40 * 60 * 1000;

struct Shoppe {
    owner: User,
    ana: User,
    phone: Phone,
    sign_in: PhoneSignIn,
    item: CatalogueItem,
}

async fn shoppe() -> Shoppe {
    let owner = User::factory().create().await.unwrap();
    let shop = Shop::factory().create().await.unwrap();
    let ana = User::factory().attendant(shop.id).create().await.unwrap();
    let phone = Phone::factory()
        .recycle(&shop)
        .recycle(&owner)
        .create()
        .await
        .unwrap();
    let sign_in = PhoneSignIn::factory()
        .recycle(&shop)
        .recycle(&phone)
        .recycle(&ana)
        .create()
        .await
        .unwrap();
    let item = CatalogueItem::factory()
        .recycle(&shop)
        .state(|i, _| i.created_ms(now_ms() - 2 * LATE_MS))
        .priced(1_500, owner.id)
        .create()
        .await
        .unwrap();
    let price = item.current_price().await.unwrap().unwrap();
    record(
        &owner,
        &shop,
        AuditEntity::Item,
        item.id,
        AuditAction::Create,
        sales_ledger::price_data(&price),
    )
    .await;
    Shoppe {
        owner,
        ana,
        phone,
        sign_in,
        item,
    }
}

impl Shoppe {
    /// A record the tablet made forty minutes ago, stored now.
    async fn stored(&self, seq: i64, kind: RecordKind) -> (Made, PhoneRecord) {
        let row = self.row(seq, kind, None).await;
        let made = Made {
            ms: row.made_ms,
            arrived_ms: row.arrived_ms,
            certain: row.time_certain,
            record: Some(RecordId {
                phone_id: row.phone_id,
                key: row.record_key.clone(),
                seq,
                waited: true,
                accepted: None,
            }),
        };
        (made, row)
    }

    async fn held(&self, seq: i64) -> PhoneRecord {
        let row = self
            .row(seq, RecordKind::Sale, Some(HeldReason::ReferenceUsed))
            .await;
        self.audit(
            &row,
            self.ana.id,
            AuditAction::Hold,
            phone_ledger::held_data(&row),
        )
        .await;
        row
    }

    async fn row(&self, seq: i64, kind: RecordKind, held: Option<HeldReason>) -> PhoneRecord {
        let arrived = now_ms();
        let factory = PhoneRecord::factory()
            .recycle(&self.phone)
            .recycle(&self.ana)
            .recycle(&self.sign_in)
            .state({
                let shop = self.phone.shop_id;
                move |r, _| {
                    r.shop_id(shop)
                        .seq(seq)
                        .kind(Some(kind))
                        .made_ms(arrived - LATE_MS)
                        .arrived_ms(arrived)
                }
            });
        match held {
            Some(reason) => factory.held(reason),
            None => factory,
        }
        .create()
        .await
        .unwrap()
    }

    async fn audit(&self, row: &PhoneRecord, actor: Uuid, action: AuditAction, data: Value) {
        AuditEntry::append(NewAuditEntry {
            actor: Some(actor),
            shop: Some(row.shop_id),
            entity: AuditEntity::PhoneRecord,
            entity_id: row.id,
            action,
            data,
        })
        .await
        .unwrap();
    }

    /// A sale in a shift opened online, and the record the sale came in.
    async fn sale(&self, seq: i64) -> (PhoneRecord, Uuid) {
        let (shop, phone) = (self.phone.shop_id, Some(self.phone.id));
        let opened = Made::at(now_ms() - 2 * LATE_MS);
        let shift = shifts::open(&self.ana, shop, Money(0), phone, &opened)
            .await
            .unwrap();
        let (row, sale) = self.sale_in(seq, Place::Shift(&shift)).await;
        (row, sale.id)
    }

    async fn sale_in(&self, seq: i64, place: Place<'_>) -> (PhoneRecord, Sale) {
        let (made, row) = self.stored(seq, RecordKind::Sale).await;
        let new = NewSale {
            submit_key: row.record_key.clone(),
            payment: NewPayment::Cash,
            lines: vec![NewLine {
                item_id: self.item.id,
                quantity: 1,
                shown_minor: 1_500,
                parts: Vec::new(),
                asked: None,
                taken: Default::default(),
                add_ons: Vec::new(),
            }],
            order_number: None,
            name: None,
        };
        let sale = sales::record(&self.ana, place, new, Some(self.phone.id), &made)
            .await
            .unwrap();
        (row, sale)
    }
}

async fn entry(id: Uuid) -> (AuditEntry, Value) {
    let entry = AuditEntry::query()
        .filter(AuditEntry::entity_id.eq(id))
        .first()
        .await
        .unwrap()
        .unwrap();
    let data = serde_json::from_str(&entry.data).unwrap();
    (entry, data)
}

async fn verify() -> ChainStatus {
    AuditGate::new(true).verify().await.unwrap()
}

async fn intact() {
    let status = verify().await;
    assert!(matches!(status, ChainStatus::Intact { .. }), "{status:?}");
}

/// Changes a row past its trigger.
async fn tamper(trigger: &str, sql: String) {
    run(&format!("DROP TRIGGER {trigger}")).await.unwrap();
    assert_eq!(run(&sql).await, Ok(1));
}

async fn broken_at(id: Uuid) {
    let (entry, _) = entry(id).await;
    assert_eq!(
        verify().await,
        ChainStatus::Broken {
            first_bad_id: entry.id
        }
    );
}

#[laravel::test]
async fn f013_history_names_the_tablet_the_attendant_and_both_times(_app: Application) {
    let s = shoppe().await;
    let (row, sale) = s.sale(1).await;

    let (entry, data) = entry(sale).await;
    assert_eq!(entry.actor_user_id, Some(s.ana.id));
    assert_eq!(data["phone_id"], json!(s.phone.id));
    assert_eq!(data["ts_ms"], json!(row.made_ms));
    assert_eq!(data["arrived_ms"], json!(row.arrived_ms));
    assert_eq!(data["time_certain"], json!(true));
    assert_eq!(data["record"]["key"], json!(row.record_key));
    assert_eq!(data["record"]["seq"], json!(1));
    intact().await;
}

#[laravel::test]
async fn f013_history_holds_every_kind_a_tablet_sends(_app: Application) {
    let s = shoppe().await;
    let phone = Some(s.phone.id);
    let (made, _) = s.stored(1, RecordKind::ShiftOpen).await;
    let shift = shifts::open(&s.ana, s.phone.shop_id, Money(0), phone, &made)
        .await
        .unwrap();
    let (_, sale) = s.sale_in(2, Place::Shift(&shift)).await;
    let (made, _) = s.stored(3, RecordKind::VoidRequest).await;
    void_requests::request(&s.ana, &sale, "wrong item", phone, &made)
        .await
        .unwrap();
    let (made, row) = s.stored(4, RecordKind::ShiftClose).await;
    let shift = shift_closings::close(&s.ana, &shift, Money(1_500), phone, &made)
        .await
        .unwrap();
    assert_eq!(shift.closed_ms, Some(row.made_ms));
    assert_eq!(shift.closed_arrived_ms, Some(row.arrived_ms));
    assert_eq!(shift.closed_key, Some(row.record_key));
    intact().await;
}

#[laravel::test]
async fn f013_history_finds_an_edited_arrival_time(_app: Application) {
    let s = shoppe().await;
    let (_, sale) = s.sale(1).await;
    let sql = format!("UPDATE sales SET arrived_ms = arrived_ms + 1 WHERE id = '{sale}'");
    tamper("sales_no_update", sql).await;
    broken_at(sale).await;
}

#[laravel::test]
async fn f013_history_finds_an_edited_stored_record(_app: Application) {
    let s = shoppe().await;
    let (row, sale) = s.sale(1).await;
    let sql = format!("UPDATE phone_records SET seq = 9 WHERE id = '{}'", row.id);
    tamper("phone_records_no_update", sql).await;
    broken_at(sale).await;
}

#[laravel::test]
async fn f013_history_finds_a_deleted_stored_record(_app: Application) {
    let s = shoppe().await;
    let (row, sale) = s.sale(1).await;
    let sql = format!("DELETE FROM phone_records WHERE id = '{}'", row.id);
    tamper("phone_records_no_delete", sql).await;
    broken_at(sale).await;
}

#[laravel::test]
async fn f013_history_finds_a_record_that_stored_nothing(_app: Application) {
    let s = shoppe().await;
    let (_, row) = s.stored(1, RecordKind::Sale).await;
    assert_eq!(
        verify().await,
        ChainStatus::Unrecorded {
            entity: "phone_records",
            id: row.id
        }
    );
}

#[laravel::test]
async fn f013_history_finds_an_edited_held_record(_app: Application) {
    let s = shoppe().await;
    let row = s.held(1).await;
    intact().await;
    let sql = format!(
        "UPDATE phone_records SET payload = '{{\"total\":1}}' WHERE id = '{}'",
        row.id
    );
    tamper("phone_records_no_update", sql).await;
    broken_at(row.id).await;
}

#[laravel::test]
async fn f013_history_finds_a_deleted_held_record(_app: Application) {
    let s = shoppe().await;
    let row = s.held(1).await;
    let sql = format!("DELETE FROM phone_records WHERE id = '{}'", row.id);
    tamper("phone_records_no_delete", sql).await;
    broken_at(row.id).await;
}

#[laravel::test]
async fn f013_history_finds_an_owners_decision_without_its_entry(_app: Application) {
    let s = shoppe().await;
    let row = s.held(1).await;
    let decision = HeldDecision::factory()
        .recycle(&s.owner)
        .state(move |d, _| d.shop_id(row.shop_id).record_id(row.id))
        .create()
        .await
        .unwrap();
    assert_eq!(
        verify().await,
        ChainStatus::Unrecorded {
            entity: "held_decisions",
            id: decision.id
        }
    );
    s.audit(
        &row,
        s.owner.id,
        AuditAction::Accept,
        phone_ledger::decision_data(&decision),
    )
    .await;
    intact().await;
}
