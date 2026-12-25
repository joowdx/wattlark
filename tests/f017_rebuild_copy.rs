//! 017 US3: the copy that is made before anything is changed.

#[path = "f017_common/rebuild.rs"]
mod common;

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use app::actions::rebuild::copy;
use common::tablet::f013 as f013_common;
use common::{Computer, busy_shop, count, files, older_shop};

/// 25 December 2026, 2:15 PM in Manila.
const AT: i64 = 1_798_179_300_000;

/// Copies the shop's data to where a rebuild at [`AT`] does.
async fn copied(shop: &Computer) -> laravel::Result<PathBuf> {
    let places = shop.places();
    let folder = copy::folder(&places, "Asia/Manila", AT)?;
    let make = async || copy::make(&places, &folder).await;
    shop.app().scope(make).await?;
    Ok(folder)
}

fn mode(path: &Path) -> u32 {
    std::fs::metadata(path).unwrap().permissions().mode() & 0o777
}

async fn holds_everything(shop: Computer) {
    let before = files(shop.data());
    let copy = copied(&shop).await.unwrap();
    assert_eq!(copy, shop.data().join("before-rebuild-20261225-141500"));
    assert_eq!(mode(&copy), 0o700);

    let photos = before
        .iter()
        .filter(|(p, _)| p.starts_with("receipt-photos"));
    assert!(photos.count() > 0);
    let is_copied = |path: &Path| {
        path.starts_with("receipt-photos")
            || path.starts_with("tls")
            || path == Path::new("master.key")
    };
    let mut kept = files(&copy);
    let database = kept.iter().position(|(p, _)| p == Path::new("wattlark.db"));
    kept.remove(database.unwrap());
    let expected: Vec<_> = before
        .iter()
        .filter(|(p, _)| is_copied(p))
        .cloned()
        .collect();
    assert_eq!(kept, expected);
    assert_eq!(mode(&copy.join("master.key")), 0o600);

    for table in ["users", "sales", "orders", "audit_log", "readings"] {
        let there = count(&shop.database(), table).await;
        assert_eq!(
            count(&copy.join("wattlark.db"), table).await,
            there,
            "{table}"
        );
        assert!(there > 0, "{table}");
    }
    let live = |(p, _): &&(PathBuf, Vec<u8>)| p == Path::new("wattlark.db");
    let now = files(shop.data());
    assert_eq!(now.iter().find(live), before.iter().find(live));
}

#[tokio::test]
async fn f017_as3_5_the_copy_has_the_database_keys_certificate_and_photos() {
    holds_everything(busy_shop().await).await;
}

#[tokio::test]
async fn f017_as3_5_the_data_of_the_version_before_is_copied_too() {
    holds_everything(older_shop().await).await;
}

/// It can be the only place where an earlier year is.
#[tokio::test]
async fn f017_as3_5_an_earlier_copy_is_never_written_to() {
    let shop = busy_shop().await;
    let earlier = shop.data().join("before-rebuild-20261225-141500");
    std::fs::create_dir(&earlier).unwrap();
    std::fs::write(earlier.join("wattlark.db"), "the year before").unwrap();

    let why = copied(&shop).await.unwrap_err().to_string();
    assert!(why.contains("before-rebuild-20261225-141500"), "{why}");
    let still = files(&earlier);
    assert_eq!(
        still,
        [(PathBuf::from("wattlark.db"), b"the year before".to_vec())]
    );
}

/// Half a copy must not be taken for a whole one.
#[tokio::test]
async fn f017_as3_5_a_copy_with_a_file_missing_is_no_copy() {
    for missing in ["master.key", "tls/cert.pem", "tls/key.pem"] {
        let shop = busy_shop().await;
        std::fs::remove_file(shop.data().join(missing)).unwrap();
        let why = copied(&shop).await.unwrap_err().to_string();
        assert!(why.contains(missing), "{why}");
        assert!(!shop.data().join("before-rebuild-20261225-141500").exists());
    }
}

/// Before the first photo there is no folder.
#[tokio::test]
async fn a_shop_without_receipt_photos_is_copied() {
    let shop = busy_shop().await;
    std::fs::remove_dir_all(shop.data().join("receipt-photos")).unwrap();
    let copy = copied(&shop).await.unwrap();
    assert!(!copy.join("receipt-photos").exists());
}
