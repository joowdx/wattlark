//! How much of each record a rebuild leaves out, for the summary before it.

use laravel::db;
use laravel::db::sqlx::AssertSqlSafe;

use super::survey::only;

#[derive(db::FromRow)]
pub struct LeftOut {
    pub sales: i64,
    pub orders: i64,
    pub in_queue: i64,
    pub shifts: i64,
    pub open_shifts: i64,
    pub to_check: i64,
}

/// An order is in the queue until the last of it is released, or voided before anything was done to it or after
/// some of it was released. A step counts unless its submission is taken back (`order_states::in_queue`).
pub(super) async fn count() -> laravel::Result<LeftOut> {
    let columns: Vec<(String,)> = db::query!("SELECT name FROM pragma_table_info('queue_entries')")
        .select_as()
        .await?;
    // Before 028 a release was always of all.
    let leaves_some = match columns.iter().any(|(name,)| name == "leaves_some") {
        true => "e.leaves_some",
        false => "0",
    };
    let left_out = format!(
        "WITH stands AS (
             SELECT e.order_id, e.step, e.ts_ms, {leaves_some} AS leaves_some FROM queue_entries e
             WHERE NOT EXISTS (
                 SELECT 1 FROM queue_entries x JOIN queue_entries u ON u.undoes_id = x.id
                 WHERE x.order_id = e.order_id AND x.submit_key = e.submit_key)
         ),
         -- What an earlier release took can be back since the one that took the rest.
         gone AS (
             SELECT s.order_id FROM stands s
             WHERE s.step = 'released' AND s.leaves_some = 0 AND NOT EXISTS (
                 SELECT 1 FROM queue_entries r
                 JOIN queue_entries x ON x.order_id = r.order_id AND x.submit_key = r.submit_key
                 JOIN queue_entries u ON u.undoes_id = x.id
                 WHERE r.order_id = s.order_id AND r.step = 'released'
                   AND r.ts_ms < s.ts_ms AND u.ts_ms > s.ts_ms)
         ),
         voided AS (
             SELECT o.id AS order_id, d.ts_ms FROM orders o
             JOIN void_requests v ON v.sale_id = o.sale_id
             JOIN void_decisions d ON d.request_id = v.id AND d.outcome = 'approve'
         )
         SELECT (SELECT count(*) FROM sales) AS sales,
                (SELECT count(*) FROM orders) AS orders,
                (SELECT count(*) FROM orders o
                 WHERE o.id NOT IN (SELECT order_id FROM gone)
                   AND (o.id NOT IN (SELECT order_id FROM voided)
                        OR (o.id IN (SELECT order_id FROM stands
                                     WHERE step IN ('put_in', 'packed', 'started', 'finished'))
                            AND NOT EXISTS (SELECT 1 FROM stands s JOIN voided v ON v.order_id = s.order_id
                                            WHERE s.order_id = o.id AND s.step = 'released'
                                              AND s.ts_ms < v.ts_ms)))
                ) AS in_queue,
                (SELECT count(*) FROM shifts) AS shifts,
                (SELECT count(*) FROM shifts WHERE closed_ms IS NULL) AS open_shifts,
                (SELECT count(*) FROM phone_records r
                 WHERE r.outcome = 'held'
                   AND NOT EXISTS (SELECT 1 FROM held_decisions d WHERE d.record_id = r.id)
                ) AS to_check"
    );
    let left_out = db::default_connection()?.query(AssertSqlSafe(left_out));
    only(left_out.select_as().await?)
}
