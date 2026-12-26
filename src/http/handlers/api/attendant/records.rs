use std::collections::HashMap;

use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::ValidRequest;
use serde::Serialize;
use serde_json::{Value, json};

use super::app_sales;
use super::refused_steps::Marked;
use crate::actions::phone_records::{self, Answer};
use crate::http::api_errors::attendant_body;
use crate::http::guards::{PhoneTokens, session_on};
use crate::http::requests::records::StoreRecords;
use crate::http::resources::{
    AppClosing, AppOrder, AppOrdersMoney, AppPayment, AppPaymentUndo, AppReader, AppSale, AppShift,
    AppVoidRequest, EarlierPayment, SaleResource, ShiftSummary, StockSubmission,
};
use crate::models::{
    LaterPayment, Order, PaymentUndoRequest, Phone, PhoneRecord, QueueEntry, RecordKind, Sale,
    ServicePhotoChange, Shift, Shop, StockEntry, User, VoidRequest,
};
use crate::services::recorder::Recorder;
use crate::support::{now_ms, on_heap};

#[derive(Serialize)]
pub struct Taken {
    results: Vec<Taking>,
    through: i64,
}

#[derive(Serialize)]
struct Taking {
    seq: i64,
    key: String,
    result: &'static str,
    body: Value,
}

/// The sale and the units now on hand of each product it sold (010 AS3-1).
#[derive(Serialize)]
struct Sold {
    #[serde(flatten)]
    sale: AppSale,
    on_hand: HashMap<Uuid, i64>,
}

/// One result per record kept, in order. A failure of the server ends the list, and answers `500`
/// only when it is empty.
pub async fn store(
    recorder: Inject<Recorder>,
    input: ValidRequest<StoreRecords>,
) -> laravel::Result<Json<Taken>> {
    let request = input.request();
    let phone = PhoneTokens::phone_or_revoked(request).await?;
    let shop = Shop::find_or_fail(phone.shop_id).await?;
    let live = recorder.live().snapshot();
    let reader = AppReader {
        shop: &shop,
        phone: phone.id,
        live: &live,
        now_ms: now_ms(),
    };
    let mut results = Vec::with_capacity(input.records.len());
    for sent in input.read().await? {
        let (seq, key) = (sent.seq, sent.key.clone());
        // A record that arrived answers for itself, whatever became of the session.
        let waits = input.attended && !phone_records::arrived(phone.id, &key).await?;
        let session = match waits {
            true => Some(session_on(request, &phone).await?),
            false => None,
        };
        let marked = Marked::by(sent.work.as_ref());
        let taken = match on_heap(|| phone_records::take(&phone, sent, session.as_ref())).await {
            Ok(Answer::Kept(row)) => on_heap(|| kept(&phone, &reader, &row)).await,
            Ok(Answer::Earlier) => Ok(("stored", json!({}))),
            Ok(Answer::Refused(error)) => {
                let mut body = attendant_body(&error).1;
                if let Some(marked) = marked {
                    marked.explain(&phone, &reader, &mut body).await?;
                }
                Ok(("refused", body))
            }
            Err(error) => Err(error),
        };
        match taken {
            Ok((result, body)) => results.push(Taking {
                seq,
                key,
                result,
                body,
            }),
            Err(error) if results.is_empty() => return Err(error),
            Err(error) => {
                laravel::report(error);
                break;
            }
        }
    }
    let through = phone_records::last_seq(phone.id).await?;
    Ok(Json(Taken { results, through }))
}

/// A kept record's result, always read from what is stored, so a repeated one answers alike.
async fn kept(
    phone: &Phone,
    reader: &AppReader<'_>,
    row: &PhoneRecord,
) -> laravel::Result<(&'static str, Value)> {
    if let Some(reason) = row.held_reason {
        return Ok(("held", json!({ "reason": reason })));
    }
    let user = User::find_or_fail(row.user_id.or_abort(500)?).await?;
    let body = match row.kind.or_abort(500)? {
        RecordKind::ShiftOpen => json!(opened(phone, &row.record_key).await?),
        RecordKind::ShiftClose => json!(closed(phone, &user, &row.record_key).await?),
        RecordKind::Sale => json!(sold(phone, &user, &row.record_key).await?),
        RecordKind::VoidRequest => json!(void_asked(reader, phone, &row.record_key).await?),
        RecordKind::Stock => {
            let entries = StockEntry::query()
                .filter(StockEntry::shop_id.eq(phone.shop_id))
                .filter(StockEntry::submit_key.eq(row.record_key.clone()))
                .order_by(StockEntry::line_no)
                .get()
                .await?;
            json!(StockSubmission::new(phone.shop_id, &entries).await?)
        }
        RecordKind::Queue => json!(marked(reader, &row.record_key).await?),
        RecordKind::Payment => json!(paid(phone, reader, &user, &row.record_key).await?),
        RecordKind::PaymentUndo => json!(undo_asked(phone, &row.record_key).await?),
        RecordKind::Photos => json!(photos_changed(reader, &row.record_key).await?),
    };
    Ok(("stored", body))
}

async fn opened(phone: &Phone, key: &str) -> laravel::Result<AppShift> {
    let shift = Shift::query()
        .filter(Shift::opened_phone_id.eq(phone.id))
        .filter(Shift::opened_key.eq(key.to_owned()))
        .first_or_fail()
        .await?;
    AppShift::load(shift).await
}

async fn closed(phone: &Phone, user: &User, key: &str) -> laravel::Result<AppClosing> {
    let shift = Shift::query()
        .filter(Shift::closed_phone_id.eq(phone.id))
        .filter(Shift::closed_key.eq(key.to_owned()))
        .first_or_fail()
        .await?;
    let shop = Shop::find_or_fail(shift.shop_id).await?;
    let summary =
        ShiftSummary::many(std::slice::from_ref(&shift), &shop.currency, now_ms()).await?;
    let sales = Sale::query()
        .filter(Sale::shift_id.eq(shift.id))
        .get()
        .await?;
    let sales = app_sales(sales, &shift, user).await?;
    let orders = AppOrdersMoney::load(&shop, &shift, &sales, user).await?;
    let shift = AppShift::load(shift).await?;
    Ok(AppClosing::new(shift, &summary[0], &sales, orders))
}

async fn sold(phone: &Phone, user: &User, key: &str) -> laravel::Result<Sold> {
    let sale = Sale::query()
        .filter(Sale::shop_id.eq(phone.shop_id))
        .filter(Sale::submit_key.eq(key.to_owned()))
        .first_or_fail()
        .await?;
    let shift = Shift::find_or_fail(sale.shift_id.or_abort(500)?).await?;
    let sold = StockEntry::query().filter(StockEntry::sale_id.eq(sale.id));
    let sold = sold.get().await?.into_iter().map(|entry| entry.item_id);
    let sale = app_sales(vec![sale], &shift, user).await?.remove(0);
    let stock = StockEntry::on_hand_all(phone.shop_id).await?;
    let on_hand = sold
        .map(|item| (item, stock.get(&item).copied().unwrap_or(0)))
        .collect();
    Ok(Sold { sale, on_hand })
}

async fn void_asked(
    reader: &AppReader<'_>,
    phone: &Phone,
    key: &str,
) -> laravel::Result<AppVoidRequest> {
    let request = VoidRequest::query()
        .filter(VoidRequest::phone_id.eq(phone.id))
        .filter(VoidRequest::submit_key.eq(key.to_owned()))
        .first_or_fail()
        .await?;
    AppVoidRequest::load(request, &reader.shop.currency).await
}

async fn marked(reader: &AppReader<'_>, key: &str) -> laravel::Result<Option<AppOrder>> {
    let entry = QueueEntry::query()
        .filter(QueueEntry::shop_id.eq(reader.shop.id))
        .filter(QueueEntry::submit_key.eq(key.to_owned()))
        .first_or_fail()
        .await?;
    AppOrder::one(reader, &Order::find_or_fail(entry.order_id).await?).await
}

async fn photos_changed(reader: &AppReader<'_>, key: &str) -> laravel::Result<Option<AppOrder>> {
    let change = ServicePhotoChange::known(reader.shop.id, key).await?;
    let order = change.or_abort(500)?.order_id;
    AppOrder::one(reader, &Order::find_or_fail(order).await?).await
}

async fn paid(
    phone: &Phone,
    reader: &AppReader<'_>,
    user: &User,
    key: &str,
) -> laravel::Result<Option<AppPayment>> {
    let payment = LaterPayment::recorded_on(phone.id, key).await?;
    let payment = payment.or_abort(500)?;
    let currency = &reader.shop.currency;
    let taken = EarlierPayment::one(&payment, user, currency).await?;
    let sale = Sale::find_or_fail(payment.sale_id).await?;
    let sale = if sale.shift_id == payment.shift_id {
        None
    } else {
        let sales = SaleResource::many(vec![sale], &[], user, currency).await?;
        sales.into_iter().next().map(AppSale::from)
    };
    Ok(taken.map(|taken| AppPayment::from(taken).for_sale(sale)))
}

async fn undo_asked(phone: &Phone, key: &str) -> laravel::Result<AppPaymentUndo> {
    let request = PaymentUndoRequest::query()
        .filter(PaymentUndoRequest::phone_id.eq(phone.id))
        .filter(PaymentUndoRequest::submit_key.eq(key.to_owned()))
        .first_or_fail()
        .await?;
    Ok(request.into())
}
