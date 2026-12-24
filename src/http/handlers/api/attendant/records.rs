use std::collections::HashMap;

use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::ValidRequest;
use serde::Serialize;
use serde_json::{Value, json};

use super::app_sales;
use crate::actions::phone_records::{self, Answer};
use crate::http::api_errors::attendant_body;
use crate::http::guards::{PhoneTokens, session_on};
use crate::http::requests::records::StoreRecords;
use crate::http::resources::{
    AppClosing, AppSale, AppShift, AppVoidRequest, ShiftSummary, StockSubmission,
};
use crate::models::{
    Phone, PhoneRecord, RecordKind, Sale, Shift, Shop, StockEntry, User, VoidRequest,
};
use crate::support::now_ms;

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
pub async fn store(input: ValidRequest<StoreRecords>) -> laravel::Result<Json<Taken>> {
    let request = input.request();
    let phone = PhoneTokens::phone_or_revoked(request).await?;
    let mut results = Vec::with_capacity(input.records.len());
    for sent in input.read().await? {
        let (seq, key) = (sent.seq, sent.key.clone());
        // A record that was kept answers for itself, whatever became of the session.
        let asked = input.attended && phone_records::known(phone.id, &key).await?.is_none();
        let session = match asked {
            true => Some(session_on(request, &phone).await?),
            false => None,
        };
        let taken = match phone_records::take(&phone, sent, session.as_ref()).await {
            Ok(Answer::Kept(row)) => kept(&phone, &row).await,
            Ok(Answer::Refused(error)) => Ok(("refused", attendant_body(&error).1)),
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
async fn kept(phone: &Phone, row: &PhoneRecord) -> laravel::Result<(&'static str, Value)> {
    if let Some(reason) = row.held_reason {
        return Ok(("held", json!({ "reason": reason })));
    }
    let user = User::find_or_fail(row.user_id.or_abort(500)?).await?;
    let body = match row.kind.or_abort(500)? {
        RecordKind::ShiftOpen => json!(opened(phone, &row.record_key).await?),
        RecordKind::ShiftClose => json!(closed(phone, &user, &row.record_key).await?),
        RecordKind::Sale => json!(sold(phone, &user, &row.record_key).await?),
        RecordKind::VoidRequest => json!(void_asked(phone, &row.record_key).await?),
        RecordKind::Stock => {
            let entries = StockEntry::query()
                .filter(StockEntry::shop_id.eq(phone.shop_id))
                .filter(StockEntry::submit_key.eq(row.record_key.clone()))
                .order_by(StockEntry::line_no)
                .get()
                .await?;
            json!(StockSubmission::new(phone.shop_id, &entries).await?)
        }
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
    let shift = AppShift::load(shift).await?;
    Ok(AppClosing::new(shift, &summary[0], &sales))
}

async fn sold(phone: &Phone, user: &User, key: &str) -> laravel::Result<Sold> {
    let sale = Sale::query()
        .filter(Sale::shop_id.eq(phone.shop_id))
        .filter(Sale::submit_key.eq(key.to_owned()))
        .first_or_fail()
        .await?;
    let shift = Shift::find_or_fail(sale.shift_id.or_abort(500)?).await?;
    let sale = app_sales(vec![sale], &shift, user).await?.remove(0);
    let stock = StockEntry::on_hand_all(phone.shop_id).await?;
    let on_hand = sale
        .lines
        .iter()
        .filter(|line| line.item_kind.stocked())
        .map(|line| (line.item_id, stock.get(&line.item_id).copied().unwrap_or(0)))
        .collect();
    Ok(Sold { sale, on_hand })
}

async fn void_asked(phone: &Phone, key: &str) -> laravel::Result<AppVoidRequest> {
    let request = VoidRequest::query()
        .filter(VoidRequest::phone_id.eq(phone.id))
        .filter(VoidRequest::submit_key.eq(key.to_owned()))
        .first_or_fail()
        .await?;
    Ok(request.into())
}
