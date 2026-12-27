//! 017 US3: a rebuild that stops changes nothing, and one that is done leaves nothing half way.

#[path = "f017_common/rebuild.rs"]
mod common;

use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use app::actions::rebuild::{Done, Places, Rebuild, swap};
use app::models::ChainStatus;
use app::services::AuditGate;
use app::support::instance_lock::InstanceLock;
use common::tablet::f013 as f013_common;
use common::{Computer, busy_shop, files, older_shop, opened, run, texts};
use laravel::db::sqlx::{Connection, raw_sql};

const MACHINES: &str = "SELECT name FROM machines ORDER BY name";

/// Rebuilds the shop's data by its first owner. Gives the folder of the copy too.
async fn rebuild(shop: &Computer, places: Places) -> laravel::Result<(PathBuf, Done)> {
    let app = shop.app();
    app.scope(async || {
        let rebuild = Rebuild::prepare(places).await?;
        let done = rebuild.run(rebuild.survey.owners[0].id).await?;
        Ok((rebuild.copy, done))
    })
    .await
}

/// All that the shop has, without the server's lock and what the rebuild copied.
fn live(shop: &Computer) -> Vec<(PathBuf, Vec<u8>)> {
    let mut files = files(shop.data());
    files.retain(|(path, _)| {
        let name = path.to_str().unwrap();
        !name.starts_with("before-rebuild-") && name != "wattlark.lock"
    });
    files
}

fn copies(shop: &Computer) -> Vec<PathBuf> {
    let there = fs::read_dir(shop.data()).unwrap();
    let there = there.map(|entry| entry.unwrap().path());
    let is_copy = |path: &PathBuf| {
        let name = path.file_name().unwrap().to_str().unwrap();
        name.starts_with("before-rebuild-")
    };
    there.filter(is_copy).collect()
}

/// The rebuild from `places` stops for the reason `why`, and the shop's files are as they were.
async fn stops(shop: &Computer, places: Places, why: &str) {
    let before = live(shop);
    let Err(reason) = rebuild(shop, places).await else {
        panic!("it went on: {why}");
    };
    let reason = reason.to_string();
    assert!(reason.contains(why), "{reason}");
    let now = live(shop);
    let names = |files: &[(PathBuf, Vec<u8>)]| files.iter().map(|f| f.0.clone()).collect();
    let (before_names, now_names): (Vec<_>, Vec<_>) = (names(&before), names(&now));
    assert_eq!(now_names, before_names, "{why}");
    assert!(now == before, "a file has other content: {why}");
}

/// A program that puts `made` where the new file's tables are wanted.
fn program(shop: &Computer, made: &Path) -> PathBuf {
    let script = shop.data().join("program.sh");
    let text = format!(
        "#!/bin/sh\nto=${{DATABASE_URL#sqlite://}}\ncp '{}' \"${{to%%\\?*}}\"\n",
        made.display()
    );
    fs::write(&script, text).unwrap();
    fs::set_permissions(&script, Permissions::from_mode(0o700)).unwrap();
    script
}

#[tokio::test]
async fn f017_as3_6_it_stops_while_the_server_runs() {
    let shop = busy_shop().await;
    let places = shop.places();
    let _server = InstanceLock::acquire(&places.lock).unwrap();
    stops(&shop, places, "Stop the server first.").await;
    assert!(copies(&shop).is_empty());
}

#[tokio::test]
async fn f017_as3_6_without_a_copy_nothing_goes_on() {
    let shop = busy_shop().await;
    fs::remove_file(shop.data().join("tls/key.pem")).unwrap();
    stops(&shop, shop.places(), "No copy was made: ").await;
    assert!(copies(&shop).is_empty());
}

#[tokio::test]
async fn f017_as3_6_it_stops_when_the_tables_are_not_made() {
    let shop = busy_shop().await;
    let program = PathBuf::from("/usr/bin/false");
    let places = Places {
        program,
        ..shop.places()
    };
    stops(
        &shop,
        places,
        "The tables of the new database were not made",
    )
    .await;
    assert_eq!(copies(&shop).len(), 1, "what was copied stays");
}

#[tokio::test]
async fn f017_as3_6_it_stops_when_the_set_up_cannot_be_copied() {
    let shop = busy_shop().await;
    run(
        &shop.database(),
        "DROP TRIGGER shops_first_queue; ALTER TABLE shops DROP COLUMN created_ms",
    )
    .await;
    stops(&shop, shop.places(), "shops.created_ms").await;
    assert_eq!(copies(&shop).len(), 1);
}

#[tokio::test]
async fn f017_as3_6_it_stops_when_the_new_file_would_not_start() {
    let shop = busy_shop().await;
    let bad = Computer::new();
    let entry =
        "INSERT INTO audit_log (id, ts_ms, entity, entity_id, action, data, prev_hash, hash)
                 SELECT '01a2aa56-9500-73a0-83f4-10d09b8ee7c5', 1, 'shop',
                        '01a2aa56-9500-73a0-83f4-10d09b8ee7c5', 'create', '{}', zeroblob(32),
                        randomblob(32)";
    run(&bad.database(), entry).await;
    let program = program(&shop, &bad.database());
    let places = Places {
        program,
        ..shop.places()
    };
    stops(&shop, places, "does not fit its own change history").await;
    assert_eq!(copies(&shop).len(), 1);
}

#[tokio::test]
async fn f017_as3_6_it_stops_when_another_program_has_the_data_open() {
    let shop = busy_shop().await;
    // As the server keeps it, so that the other one has the journal too.
    run(&shop.database(), "PRAGMA journal_mode = wal").await;
    let mut other = opened(&shop.database()).await;
    raw_sql(MACHINES).execute(&mut other).await.unwrap();
    let before = files(shop.data());
    let why = match rebuild(&shop, shop.places()).await {
        Ok(_) => panic!("it went on"),
        Err(why) => why.to_string(),
    };
    assert!(
        why.contains("Another program has the shop's data open"),
        "{why}"
    );
    let main = |files: &[(PathBuf, Vec<u8>)]| {
        let of = files
            .iter()
            .find(|(path, _)| path == Path::new("wattlark.db"));
        of.unwrap().1.clone()
    };
    assert!(main(&files(shop.data())) == main(&before));
    assert!(!shop.data().join("wattlark.db.new").exists());
    assert_eq!(copies(&shop).len(), 1);
}

async fn takes_its_place(shop: Computer) {
    let photos = live(&shop).into_iter();
    let photos: Vec<_> = photos
        .filter(|(p, _)| p.starts_with("receipt-photos"))
        .collect();
    assert!(!photos.is_empty());
    let machines = texts(&shop.database(), MACHINES).await;

    let (copy, done) = rebuild(&shop, shop.places()).await.unwrap();
    assert_eq!(copies(&shop), std::slice::from_ref(&copy));
    assert!(done.photos_left.is_empty());
    let names: Vec<_> = live(&shop).into_iter().map(|(path, _)| path).collect();
    let expected = ["master.key", "tls/cert.pem", "tls/key.pem", "wattlark.db"];
    assert_eq!(names, expected.map(PathBuf::from));
    let mode = fs::metadata(shop.database()).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
    let mut kept = files(&copy);
    kept.retain(|(path, _)| path.starts_with("receipt-photos"));
    assert!(kept == photos);

    assert_eq!(texts(&shop.database(), MACHINES).await, machines);
    assert_eq!(common::count(&shop.database(), "sales").await, 0);
    let app = shop.app();
    let start = app
        .scope(async || AuditGate::new(false).verify().await)
        .await;
    assert!(matches!(start.unwrap(), ChainStatus::Intact { .. }));
}

#[tokio::test]
async fn f017_as3_6_the_new_file_takes_the_place_of_the_old_one() {
    takes_its_place(busy_shop().await).await;
}

#[tokio::test]
async fn f017_as3_6_the_new_file_takes_the_place_of_one_of_the_version_before() {
    takes_its_place(older_shop().await).await;
}

/// A server that was killed left its last saves in the journal only.
#[tokio::test]
async fn f017_as3_6_what_the_old_journal_held_goes_on_and_the_journal_does_not() {
    let shop = busy_shop().await;
    let mut server = opened(&shop.database()).await;
    let last = "PRAGMA journal_mode = wal;
                UPDATE machines SET name = 'Washer One' WHERE name = 'Washer 1'";
    raw_sql(last).execute(&mut server).await.unwrap();
    let killed = files(shop.data());
    server.close().await.unwrap();
    for (path, bytes) in killed {
        fs::write(shop.data().join(path), bytes).unwrap();
    }
    assert!(shop.data().join("wattlark.db-wal").exists());

    let (copy, _) = rebuild(&shop, shop.places()).await.unwrap();
    let names = files(shop.data()).into_iter().map(|(path, _)| path);
    let journals = names.filter(|p| p.to_str().unwrap().contains("wattlark.db-"));
    assert_eq!(journals.count(), 0);
    for database in [shop.database(), copy.join("wattlark.db")] {
        let machines = texts(&database, MACHINES).await;
        assert!(machines.contains(&"Washer One".to_owned()), "{machines:?}");
    }
}

#[tokio::test]
async fn f017_as3_6_photos_that_cannot_be_removed_leave_it_done() {
    let shop = busy_shop().await;
    let of_shop = fs::read_dir(shop.data().join("receipt-photos")).unwrap();
    let of_shop = of_shop.map(|entry| entry.unwrap().path()).next().unwrap();
    fs::set_permissions(&of_shop, Permissions::from_mode(0o500)).unwrap();
    let done = rebuild(&shop, shop.places()).await;
    fs::set_permissions(&of_shop, Permissions::from_mode(0o700)).unwrap();
    let left = done.unwrap().1.photos_left.concat();
    let photos = shop.data().join("receipt-photos");
    assert!(left.contains(photos.to_str().unwrap()), "{left}");
    assert_eq!(common::count(&shop.database(), "sales").await, 0);
    assert!(fs::read_dir(of_shop).unwrap().next().is_some());
}

#[tokio::test]
async fn f017_as3_6_only_photos_that_are_in_the_copy_are_removed() {
    let shop = busy_shop().await;
    let photos = shop.data().join("receipt-photos");
    let copy = shop.data().join("a-copy");
    fs::create_dir_all(copy.join("a-shop")).unwrap();
    fs::create_dir_all(photos.join("a-shop")).unwrap();
    for file in [copy.join("a-shop/one.jpg"), photos.join("a-shop/one.jpg")] {
        fs::write(file, "one").unwrap();
    }
    let others = files(&photos).len() - 1;
    swap::remove_photos(&photos, &copy).unwrap();
    assert_eq!(files(&photos).len(), others);
    assert!(!photos.join("a-shop/one.jpg").exists());
}
