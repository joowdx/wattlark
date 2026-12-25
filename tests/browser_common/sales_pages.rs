//! The pages of Sales, for the tests of what they share.

use app::models::User;
use laravel::str::Uuid;

use super::{Api, records, seed};

/// Each page of Sales that has a tab, in their order.
pub fn sales_pages(shop: Uuid) -> [String; 7] {
    [
        "shifts",
        "void-requests",
        "held-records",
        "item-sales",
        "stock",
        "reconciliations",
        "counter",
    ]
    .map(|page| format!("/shops/{shop}/{page}"))
}

/// Every page of Sales in a shop with something on each: those that have a tab, then those opened
/// from them.
pub async fn sales_pages_of_a_selling_shop(t: &Api) -> Vec<String> {
    let f = seed(t).await;
    // Before `records` opens a shift: from then on every sale belongs to it.
    let jude = User::factory().state(|u, _| u.username("jude"));
    let jude = jude.create().await.unwrap();
    let method = super::a_method_with_a_sale(f.shop, &jude).await;
    let date = super::a_no_shift_day(f.shop, &jude).await;
    let records = records(&f).await;
    super::a_tablet_that_is_away(f.shop).await;
    let opened_from_a_tab = [
        format!("/shifts/{}", records.shift.id),
        format!("/shifts/{}/reconciliation", records.shift.id),
        format!("/shops/{}/no-shift-sales/{date}", f.shop),
        format!("/payment-methods/{method}/sales"),
        format!("/payment-methods/{method}/sales?from={date}&to={date}"),
        format!("/items/{}/stock", records.product.id),
        format!("/machines/{}/reconciliation", f.machine),
    ];
    sales_pages(f.shop)
        .into_iter()
        .chain(opened_from_a_tab)
        .collect()
}
