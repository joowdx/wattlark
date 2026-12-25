//! The events list of the owner screens (005 AS4-1 to AS4-3): filtered by the shop's local
//! dates, newest first, a page at a time.

use laravel::str::Uuid;
use laravel::time::civil::Date;

use crate::models::{Event, EventFilter, EventKind, GapCause, Shop};
use crate::support::shop_time;

/// Events on one page of the list.
pub const PAGE: i64 = 100;

/// What the owner filters by; `None` matches everything.
#[derive(Debug, Clone, Default)]
pub struct ShopEventFilter {
    pub machine: Option<Uuid>,
    pub kind: Option<EventKind>,
    pub cause: Option<GapCause>,
    /// First and last shop-local day, both included.
    pub from: Option<Date>,
    pub to: Option<Date>,
    pub before_id: Option<Uuid>,
}

/// One page of `shop`'s events that overlap the filter's days in the shop's time zone.
pub async fn page(shop: &Shop, f: ShopEventFilter) -> laravel::Result<Vec<Event>> {
    let (from_ms, to_ms) = shop_time::local_range_ms(f.from, f.to, &shop.time_zone)?;
    Event::page(EventFilter {
        shop: shop.id,
        machine: f.machine,
        meter: None,
        kind: f.kind,
        cause: f.cause,
        from_ms,
        to_ms,
        before_id: f.before_id,
        limit: PAGE,
    })
    .await
}
