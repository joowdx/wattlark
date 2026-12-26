//! Every payment of a shop as one list, whether the sale was paid at once or later (026 research R1). One that
//! paid several sales of an order is one row, that of the first of them (024 research R9).
//! Nothing is copied: a row is worked out from the sale or the later payment.

use laravel::db::{self, Builder, Raw, col};
use laravel::str::Uuid;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::models::{ReceiptState, RefSource, Shop};
use crate::services::joined_payments::NotCounted;
use crate::services::money_taken::Left;
use crate::support::shop_time;

/// A payment. Its `id` is that of the later payment, or of the sale when it was paid at once.
#[derive(Clone, Debug, db::FromRow)]
pub struct PaymentRow {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub sale_id: Uuid,
    pub later_payment_id: Option<Uuid>,
    pub user_id: Uuid,
    pub phone_id: Option<Uuid>,
    pub ts_ms: i64,
    pub arrived_ms: i64,
    pub time_certain: bool,
    /// None for cash.
    pub version_id: Option<Uuid>,
    pub method_id: Option<Uuid>,
    /// All that was paid in one go.
    pub amount_minor: i64,
    pub payment_ref: Option<String>,
    pub ref_source: Option<RefSource>,
    pub ref_read: Option<String>,
    pub photo_sha256: Option<String>,
    pub amount_read_minor: Option<i64>,
    /// Whether anything of the receipt but its amount was kept.
    pub has_details: bool,
    pub read_reference: Option<String>,
    pub instapay: Option<String>,
    pub read_day: Option<String>,
    pub read_time: Option<String>,
    pub account: Option<String>,
    pub account_name: Option<String>,
    pub fee_minor: Option<i64>,
    pub state: Option<ReceiptState>,
    pub account_fits: Option<bool>,
    pub date_fits: Option<bool>,
    pub received: bool,
    /// Who gave the latest answer, received or not.
    pub received_by: Option<Uuid>,
    pub received_ms: Option<i64>,
    /// Another payment that counts and has the same number.
    pub twin_id: Option<Uuid>,
}

impl PaymentRow {
    /// Whether the receipt shows another amount, and not only the fee on top.
    pub fn amount_differs(&self) -> bool {
        let paid = self.amount_minor;
        let fee = self.fee_minor.unwrap_or(0);
        let fits = |read: i64| read == paid || read - fee == paid;
        self.amount_read_minor.is_some_and(|read| !fits(read))
    }
}

/// The payments of one shop, and which of them do not count.
#[derive(Clone, Debug)]
pub struct PaymentRows {
    shop: Uuid,
    left: NotCounted,
}

impl PaymentRows {
    pub async fn of(shop: Uuid) -> laravel::Result<Self> {
        let left = NotCounted::of(shop).await?;
        Ok(Self { shop, left })
    }

    /// Why a payment does not count; None for one that does.
    pub fn left(&self, payment: Uuid) -> Option<Left> {
        self.left.payments.get(&payment).copied()
    }

    /// All of them, in no order.
    pub fn query(&self) -> Builder {
        let left = json(self.left.payments.keys());
        let rows = json(&self.left.later_rows);
        db::table(source(&left, &rows)).filter(col("shop_id").eq(self.shop))
    }

    pub fn counts(&self) -> Raw {
        let left = json(self.left.payments.keys());
        db::raw!("id NOT IN (SELECT value FROM json_each({left}))")
    }

    /// How many need a look, of any day.
    pub async fn to_check(&self) -> laravel::Result<u64> {
        let query = self.query().filter(self.counts()).filter(needs_a_look());
        query.count().await
    }
}

/// The payments that `ids` are of: a sale paid at once, or any row of a later payment. One bound value, because SQLite takes at most 32,766
/// of them; PostgreSQL has `json_array_elements_text` for it.
pub fn one_of(ids: impl IntoIterator<Item = Uuid>) -> Raw {
    let ids = json(ids);
    db::raw!(
        "(id IN (SELECT value FROM json_each({ids}))
          OR id IN (SELECT w.with_id FROM later_payments w
                    WHERE w.id IN (SELECT value FROM json_each({ids})) AND w.with_id IS NOT NULL))"
    )
}

/// Paid by a method and not ticked. To be used with [`PaymentRows::counts`].
pub fn not_received() -> Raw {
    db::raw!("(version_id IS NOT NULL AND NOT received)")
}

/// Something about it does not fit (research R7) and the owner has not ticked it. To be used with
/// [`PaymentRows::counts`].
pub fn needs_a_look() -> Raw {
    db::raw!(
        "(version_id IS NOT NULL AND NOT received
          AND (state IN ('processing', 'failed') OR account_fits = 0 OR date_fits = 0
               OR (amount_read_minor <> amount_minor
                   AND amount_read_minor - coalesce(fee_minor, 0) <> amount_minor)
               OR twin_id IS NOT NULL))"
    )
}

/// Paid on one of the shop's `days`.
pub fn paid_on(
    query: Builder,
    shop: &Shop,
    (from, to): (Option<Date>, Option<Date>),
) -> laravel::Result<Builder> {
    let (from_ms, to_ms) = shop_time::local_range_ms(from, to, &shop.time_zone)?;
    let mut query = query;
    if let Some(from) = from_ms {
        query = query.filter(col("ts_ms").ge(from));
    }
    if let Some(to) = to_ms {
        query = query.filter(col("ts_ms").lt(to));
    }
    Ok(query)
}

/// The newest first, in an order that no two rows share.
pub fn newest_first(query: Builder) -> Builder {
    query
        .order_by(col("ts_ms").desc())
        .order_by(col("id").desc())
}

fn json(keys: impl IntoIterator<Item = impl Serialize>) -> String {
    let keys: Vec<_> = keys.into_iter().collect();
    serde_json::to_string(&keys).expect("ids are JSON")
}

/// The list as a table. The keys of references are written as `support::reference::key_sql` writes them,
/// or the indexes on them are not used. `left` are those that do not count: they are nobody's twin,
/// and `rows_left` the rows of later payments that do not: `counted_minor` is without them.
/// The `+` before `ts_ms` keeps SQLite from walking the index on the time instead of that on the key.
fn source(left: &str, rows_left: &str) -> Raw {
    db::raw!(
        "(SELECT p.*, v.method_id,
                 d.id IS NOT NULL AS has_details, d.reference AS read_reference,
                 d.instapay, d.instapay_key, d.read_day, d.read_time, d.account, d.account_name,
                 d.fee_minor, d.state, d.account_fits, d.date_fits,
                 coalesce(r.received, 0) AS received, r.user_id AS received_by, r.ts_ms AS received_ms,
                 coalesce(
                     (SELECT s.id FROM sales s
                      WHERE s.shop_id = p.shop_id AND s.id <> p.id
                        AND upper(replace(replace(s.payment_ref, ' ', ''), '-', '')) = p.ref_key
                        AND s.id NOT IN (SELECT value FROM json_each({left}))
                      ORDER BY +s.ts_ms, s.id LIMIT 1),
                     (SELECT l.id FROM later_payments l
                      WHERE l.shop_id = p.shop_id AND l.id <> p.id
                        AND upper(replace(replace(l.payment_ref, ' ', ''), '-', '')) = p.ref_key
                        AND l.id NOT IN (SELECT value FROM json_each({left}))
                      ORDER BY +l.ts_ms, l.id LIMIT 1),
                     (SELECT coalesce(o.payment_id, o.sale_id) FROM receipt_details o
                      WHERE o.shop_id = p.shop_id AND o.instapay_key = d.instapay_key AND o.id <> d.id
                        AND (o.read_day IS NULL OR d.read_day IS NULL OR o.read_day = d.read_day)
                        AND coalesce(o.payment_id, o.sale_id)
                            NOT IN (SELECT value FROM json_each({left}))
                      ORDER BY o.id LIMIT 1)
                 ) AS twin_id
          FROM (SELECT id, shop_id, id AS sale_id, NULL AS later_payment_id, recorded_by AS user_id,
                       phone_id, ts_ms, arrived_ms, time_certain, payment_version_id AS version_id,
                       total_minor AS amount_minor, total_minor AS counted_minor, payment_ref,
                       upper(replace(replace(payment_ref, ' ', ''), '-', '')) AS ref_key,
                       ref_source, ref_read, photo_sha256, amount_read_minor
                FROM sales WHERE payment <> 'later'
                UNION ALL
                SELECT id, shop_id, sale_id, id, user_id,
                       phone_id, ts_ms, arrived_ms, time_certain, payment_version_id,
                       amount_minor + coalesce((SELECT sum(w.amount_minor) FROM later_payments w
                                                WHERE w.with_id = l.id), 0),
                       CASE WHEN id IN (SELECT value FROM json_each({rows_left})) THEN 0
                            ELSE amount_minor END
                         + coalesce((SELECT sum(w.amount_minor) FROM later_payments w
                                     WHERE w.with_id = l.id
                                       AND w.id NOT IN (SELECT value FROM json_each({rows_left}))), 0),
                       payment_ref,
                       upper(replace(replace(payment_ref, ' ', ''), '-', '')),
                       ref_source, ref_read, photo_sha256, amount_read_minor
                FROM later_payments l WHERE with_id IS NULL) p
          LEFT JOIN payment_method_versions v ON v.id = p.version_id
          LEFT JOIN receipt_details d
            ON d.sale_id = p.sale_id AND d.payment_id IS NOT DISTINCT FROM p.later_payment_id
          LEFT JOIN received_entries r
            ON r.id = (SELECT e.id FROM received_entries e
                       WHERE e.sale_id = p.sale_id
                         AND e.payment_id IS NOT DISTINCT FROM p.later_payment_id
                       ORDER BY e.ts_ms DESC, e.id DESC LIMIT 1)
         ) payments"
    )
}
