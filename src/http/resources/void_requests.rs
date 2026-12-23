use std::collections::HashMap;

use laravel::str::Uuid;
use serde::Serialize;

use super::SaleResource;
use super::sales::VoidInfo;
use crate::models::{Sale, Shift, Shop, User, VoidRequest};

/// How many answered requests the list keeps below the waiting ones.
const DECIDED_SHOWN: usize = 50;

/// One void request with its sale, as the owner's list shows it (003 contracts/ui-props.md
/// `VoidRequests`).
#[derive(Debug, Serialize)]
pub struct VoidRequestRow {
    #[serde(flatten)]
    pub info: VoidInfo,
    pub sale: SaleResource,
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
        let sales = Sale::query()
            .filter(Sale::id.is_in(requests.iter().map(|r| r.sale_id)))
            .get()
            .await?;
        let shift_of: HashMap<Uuid, Option<Uuid>> =
            sales.iter().map(|s| (s.id, s.shift_id)).collect();
        let shifts = Shift::query()
            .filter(Shift::id.is_in(shift_of.values().copied().flatten()))
            .get()
            .await?;
        let sales = SaleResource::many(sales, &shifts, viewer, &shop.currency).await?;
        let rows = sales.iter().flat_map(|sale| {
            sale.voids.iter().map(|info| Self {
                info: info.clone(),
                sale: sale.clone(),
                shift_id: shift_of[&sale.id],
            })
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
