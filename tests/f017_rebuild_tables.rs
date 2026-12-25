//! 017 US3: a rebuild knows what to do with every table (data-model.md "Carried over", "Left out").

#[path = "f017_common/on_file.rs"]
mod on_file;

use std::collections::BTreeMap;

use app::actions::rebuild::carried::{CARRIED, LEFT_OUT, OWN, unlisted};
use laravel::db;
use laravel::testing::prelude::*;
use on_file::Computer;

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
