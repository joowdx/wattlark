//! 017 US3: a rebuild knows what to do with every table (data-model.md "Carried over", "Left out").

#[path = "f017_common/rebuild.rs"]
mod common;

use std::collections::BTreeMap;

use app::actions::rebuild::carried::{CARRIED, LEFT_OUT, OWN, unlisted};
use laravel::db;

use common::on_file::PROGRAM;
use common::tablet::f013 as f013_common;
use common::{Computer, busy_shop, number, older_shop, run, shop_before_022, texts};

#[laravel::test]
async fn f017_as3_2_every_table_is_carried_over_or_left_out() {
    let rows: Vec<(String,)> = Computer::new()
        .app()
        .scope(async || {
            db::query!("SELECT name FROM sqlite_schema WHERE type = 'table'")
                .select_as()
                .await
                .unwrap()
        })
        .await;
    let tables: Vec<String> = rows.into_iter().map(|(name,)| name).collect();
    assert_eq!(unlisted(&tables), Vec::<&str>::new());

    let carried = CARRIED.iter().map(|c| c.table);
    let mut times: BTreeMap<&str, usize> = BTreeMap::new();
    for table in carried.chain(LEFT_OUT.iter().copied()) {
        *times.entry(table).or_default() += 1;
        assert!(tables.iter().any(|t| t == table), "{table} is gone");
    }
    assert_eq!(times.values().max(), Some(&1), "{times:?}");
    assert_eq!(times.len() + OWN.len(), tables.len());
}

#[test]
fn f017_as3_2_a_table_nobody_listed_is_named() {
    let tables = ["shops", "sales", "migrations", "packages"].map(String::from);
    assert_eq!(unlisted(&tables), ["packages"]);
}

/// Of 018 and 021: a package of two washes, and a service with a photo that is followed.
const ADDED: &str =
    "INSERT INTO catalogue_items (id, shop_id, name, kind, icon, colour, created_ms,
        asks_photo, asks_name, tracked)
    SELECT '01a2aa56-0000-7000-8000-000000000021', shop_id, 'Ironing', 'service', 'Footprints', 3,
           1, 'required', 'optional', 1 FROM catalogue_items WHERE name = 'Wash';
    INSERT INTO catalogue_items (id, shop_id, name, kind, icon, colour, created_ms)
    SELECT '01a2aa56-0000-7000-8000-000000000022', shop_id, 'Two washes', 'package', 'package', 3,
           1 FROM catalogue_items WHERE name = 'Wash';
    INSERT INTO package_parts (id, shop_id, package_id, from_ms, part_no, quantity, set_by)
    SELECT '01a2aa56-0000-7000-8000-000000000023', shop_id,
           '01a2aa56-0000-7000-8000-000000000022', 1, 1, 2,
           (SELECT id FROM users WHERE username = 'owner')
    FROM catalogue_items WHERE name = 'Wash';
    INSERT INTO package_part_items (id, shop_id, part_id, item_id, usual)
    SELECT '01a2aa56-0000-7000-8000-000000000024', shop_id,
           '01a2aa56-0000-7000-8000-000000000023', id, 1
    FROM catalogue_items WHERE name = 'Wash';";

fn rebuild(shop: &Computer) {
    let out = shop
        .command(PROGRAM)
        .args(["wattlark:rebuild", "--yes"])
        .output();
    let out = out.unwrap();
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{said}");
}

/// All that is in `table`, but the times that the rebuild wrote itself. A channel is called by its
/// meter: that of a plug from before 022 has the plug's id, one of today has its own.
async fn rows(shop: &Computer, table: &str) -> Vec<String> {
    let columns = format!(
        "SELECT group_concat(CASE
             WHEN type = 'BLOB' THEN 'hex(' || name || ')'
             WHEN '{table}.' || name = 'meter_channels.id' THEN 'meter_id'
             WHEN name = 'channel_id'
             THEN '(SELECT c.meter_id FROM meter_channels c WHERE c.id = channel_id)'
             ELSE name END)
         FROM pragma_table_info('{table}') WHERE '{table}.' || name NOT IN
             ('machine_channels.from_ms', 'appliance_profiles.created_ms')"
    );
    let columns = &texts(&shop.database(), &columns).await[0];
    let rows = format!("SELECT json_array({columns}) FROM {table} ORDER BY 1");
    texts(&shop.database(), &rows).await
}

/// Carried tables that the busy shop has no rows in; `f024_rebuild.rs`, `f025_rebuild.rs` and
/// `f027_rebuild.rs` have those of 024, 025 and 027.
const UNUSED: [&str; 13] = [
    "shop_icons",
    "item_ways",
    "add_on_sets",
    "add_on_set_items",
    "item_families",
    "item_options",
    "item_option_values",
    "variant_values",
    "add_on_set_not_for",
    "use_sets",
    "use_set_items",
    "left_out_sets",
    "left_out_items",
];

async fn has_what_a_shop_of_today_has(older: Computer, today: Computer, tables: &[&str]) {
    let old = "SELECT count(*) FROM devices WHERE model IS NULL AND driver = 'fake.plug'";
    assert!(number(&older.database(), old).await > 0);
    rebuild(&older);
    rebuild(&today);
    for table in tables {
        let expected = rows(&today, table).await;
        assert!(!expected.is_empty() || UNUSED.contains(table), "{table}");
        assert_eq!(rows(&older, table).await, expected, "{table}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn f017_as3_2_the_plugs_of_before_017_are_meters() {
    let tables = ["meters", "machine_channels", "vendor_accounts", "events"];
    has_what_a_shop_of_today_has(older_shop().await, busy_shop().await, &tables).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn f017_as3_2_a_shop_of_before_022_keeps_everything() {
    let (older, today) = (shop_before_022().await, busy_shop().await);
    for shop in [&older, &today] {
        run(&shop.database(), ADDED).await;
    }
    let tables = CARRIED.iter().map(|c| c.table);
    // Written at the rebuild, with ids of its own.
    let tables: Vec<_> = tables.filter(|t| *t != "stock_entries").collect();
    has_what_a_shop_of_today_has(older, today, &tables).await;
}
