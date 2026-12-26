use std::collections::HashMap;

use laravel::str::Uuid;
use serde::Serialize;

use super::sales::VoidInfo;
use super::{PaymentResource, SaleResource};
use crate::models::{LaterPayment, PaymentUndoRequest, Sale, Shift, Shop, User, VoidRequest};

/// How many answered requests the list keeps below the waiting ones.
const DECIDED_SHOWN: usize = 50;

/// One request to void a sale, or to take back a later payment (014 FR-035), with its sale, as the owner's list shows it (003 contracts/ui-props.md
/// `VoidRequests`).
#[derive(Debug, Serialize)]
pub struct VoidRequestRow {
    #[serde(flatten)]
    pub info: VoidInfo,
    pub sale: SaleResource,
    /// The payment to take back; none when the whole sale is to be voided.
    pub payment: Option<PaymentResource>,
    /// None for an owner's sale with no shift.
    pub shift_id: Option<Uuid>,
}

impl VoidRequestRow {
    /// The shop's requests: the waiting ones first, oldest first, then the latest answered.
    pub async fn for_shop(shop: &Shop, viewer: &User) -> laravel::Result<Vec<Self>> {
        let requests = VoidRequest::query()
            .filter(VoidRequest::shop_id.eq(shop.id))
            .get()
            .await?;
        let undos = PaymentUndoRequest::query()
            .filter(PaymentUndoRequest::shop_id.eq(shop.id))
            .get()
            .await?;
        let payments = LaterPayment::query()
            .filter(LaterPayment::id.is_in(undos.iter().map(|r| r.payment_id)))
            .get()
            .await?;
        let asked = requests.iter().map(|r| r.sale_id);
        let asked = asked.chain(payments.iter().map(|p| p.sale_id));
        let sales = Sale::query()
            .filter(Sale::id.is_in(asked.collect::<Vec<_>>()))
            .get()
            .await?;
        let shift_of: HashMap<Uuid, Option<Uuid>> =
            sales.iter().map(|s| (s.id, s.shift_id)).collect();
        let shifts = Shift::query()
            .filter(Shift::id.is_in(shift_of.values().copied().flatten()))
            .get()
            .await?;
        let sales = SaleResource::many(sales, &shifts, viewer, &shop).await?;
        let rows = sales.iter().flat_map(|sale| {
            let row = |info: &VoidInfo, payment: Option<&PaymentResource>| Self {
                info: info.clone(),
                sale: sale.clone(),
                payment: payment.cloned(),
                shift_id: shift_of[&sale.id],
            };
            let voids = sale.voids.iter().map(move |info| row(info, None));
            let undos = sale.payments.iter().flat_map(move |paid| {
                let undos = paid.undos.iter();
                undos.map(move |info| row(info, Some(paid)))
            });
            voids.chain(undos)
        });
        let (mut pending, mut decided): (Vec<_>, Vec<_>) =
            rows.partition(|r| r.info.decision.is_none());
        pending.sort_by_key(|r| r.info.requested_ms);
        decided.sort_by_key(|r| std::cmp::Reverse(r.info.decision.as_ref().map(|d| d.ts_ms)));
        decided.truncate(DECIDED_SHOWN);
        pending.extend(decided);
        Ok(pending)
    }
}
