//! 017 US3: what the owner is told before a rebuild, and what stops it.

#[path = "f017_common/rebuild.rs"]
mod common;

use app::actions::rebuild::survey::{self, Survey};
use app::support::now_ms;
use common::tablet::f013 as f013_common;
use common::{Computer, busy_shop, number, older_shop, run};
use f013_common::MINUTE;

async fn surveyed(computer: &Computer) -> laravel::Result<Survey> {
    let read = async || survey::read(&computer.database(), now_ms()).await;
    computer.app().scope(read).await
}

async fn refused(computer: &Computer) -> String {
    match surveyed(computer).await {
        Ok(_) => panic!("the rebuild went on"),
        Err(why) => why.to_string(),
    }
}

async fn seen(computer: &Computer, name: &str, ms: i64) {
    let seen = format!("UPDATE phones SET last_seen_ms = {ms} WHERE name = '{name}'");
    run(&computer.database(), &seen).await;
}

#[tokio::test]
async fn f017_as3_4_records_that_wait_on_a_device_stop_it() {
    let shop = busy_shop().await;
    let waiting = "UPDATE phones SET waiting = 3 WHERE name = 'Counter phone'";
    run(&shop.database(), waiting).await;
    // 13 August 2025, 2:05 PM in Manila.
    seen(&shop, "Counter phone", 1_755_065_100_000).await;
    assert_eq!(
        refused(&shop).await,
        "Counter phone has 3 records that were not sent (last seen Aug 13, 2:05 PM). Let it \
         connect first, or remove it under Devices."
    );

    let one = "UPDATE phones SET waiting = 1 WHERE name = 'Counter phone'";
    run(&shop.database(), one).await;
    let why = refused(&shop).await;
    assert!(
        why.starts_with("Counter phone has 1 record that was not sent"),
        "{why}"
    );
}

#[tokio::test]
async fn f017_as3_4_a_removed_device_does_not_stop_it() {
    let shop = busy_shop().await;
    let lost = "SELECT waiting FROM phones WHERE name = 'Lost tablet' AND revoked_ms > 0";
    assert_eq!(number(&shop.database(), lost).await, 2);
    surveyed(&shop).await.unwrap();
}

/// What it says of the shop, whichever version kept it.
async fn says_what_is_there(shop: Computer) {
    let now = shop.app().scope(async || now_ms()).await;
    seen(&shop, "Back tablet", now - 26 * 60 * MINUTE).await;
    let found = surveyed(&shop).await.unwrap();

    assert_eq!(found.shops.len(), 2);
    let owners: Vec<_> = found.owners.iter().map(|o| o.username.as_str()).collect();
    assert_eq!(owners, ["owner"]);
    let kept = &found.kept;
    assert_eq!((kept.accounts, kept.machines, kept.meters), (4, 4, 5));
    // The method that the owner deleted is not one that the shop has.
    assert_eq!((kept.items, kept.payment_methods), (8, 3));
    let mut stock: Vec<_> = found
        .stock
        .iter()
        .map(|s| (s.item.as_str(), s.units))
        .collect();
    stock.sort_unstable();
    let sachets = 24 + 5 - 2;
    assert_eq!(
        stock,
        [
            ("Bleach", -2),
            ("Detergent sachet", sachets),
            ("Softener", 7),
            ("Starch", 4)
        ]
    );

    let left = &found.left_out;
    assert_eq!((left.sales, left.orders, left.in_queue), (7, 4, 2));
    assert_eq!((left.shifts, left.open_shifts, left.to_check), (2, 1, 1));

    let devices: Vec<_> = found
        .devices
        .iter()
        .map(|d| (d.name.as_str(), d.removed, d.missing.as_slice()))
        .collect();
    assert_eq!(
        devices,
        [
            ("Back tablet", false, &[][..]),
            ("Counter phone", false, &[(15, 15)][..]),
            ("Lost tablet", true, &[][..]),
        ]
    );
    let back = found.devices[0].last_seen(now).unwrap();
    assert!(!back.contains("today") && back.contains(", "), "{back}");
}

#[tokio::test]
async fn f017_as3_4_it_says_what_is_kept_and_what_is_left_out() {
    says_what_is_there(busy_shop().await).await;
}

#[tokio::test]
async fn f017_as3_4_it_reads_the_data_of_the_version_before() {
    says_what_is_there(older_shop().await).await;
}

/// The server would find it too, but only after the old data is gone.
#[tokio::test]
async fn f017_as3_4_a_changed_history_stops_it() {
    let shop = busy_shop().await;
    let change = "DROP TRIGGER audit_log_no_update;
        UPDATE audit_log SET data = '{}' WHERE action = 'record' AND entity = 'sale'";
    run(&shop.database(), change).await;
    let why = refused(&shop).await;
    assert!(why.contains("change history"), "{why}");
}

/// Left out without a word, it would be lost.
#[tokio::test]
async fn a_table_that_nobody_listed_stops_it() {
    let shop = busy_shop().await;
    run(&shop.database(), "CREATE TABLE loyalty_cards (id TEXT)").await;
    let why = refused(&shop).await;
    assert!(why.contains("loyalty_cards"), "{why}");
}
