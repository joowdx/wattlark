//! A picture the owner chose in the browser, until it goes with a sale or an order (021 research R9): a
//! file without a row, for a day.

use std::time::{Duration, UNIX_EPOCH};

use laravel::storage::Bytes;
use laravel::str::Uuid;
use laravel::stream::TryStreamExt;

use super::service_photos::{disk, read};
use crate::support::sha256_hex;

/// Beside the folders of the shops.
pub const FOLDER: &str = "drafts";
const KEPT_MS: i64 = 24 * 60 * 60 * 1000;

fn path(shop: Uuid, sha256: &str) -> String {
    format!("{FOLDER}/{shop}/{sha256}.jpg")
}

/// Keeps a light picture, and gives its fingerprint.
pub async fn keep(shop: Uuid, light: Bytes) -> laravel::Result<String> {
    let sha256 = sha256_hex(&light);
    disk()?.put(&path(shop, &sha256), light).await?;
    Ok(sha256)
}

/// The picture with this fingerprint; None once it is gone.
pub async fn find(shop: Uuid, sha256: &str) -> laravel::Result<Option<Bytes>> {
    read(&path(shop, sha256)).await
}

/// Removes those that no sale or order can take any more.
pub async fn remove_old(now_ms: i64) -> laravel::Result<()> {
    let over = u64::try_from(now_ms - KEPT_MS).unwrap_or_default();
    let over = UNIX_EPOCH + Duration::from_millis(over);
    let drafts: Vec<String> = disk()?.all_files(FOLDER).try_collect().await?;
    for draft in drafts {
        let kept = disk()?.last_modified(&draft).await?;
        if kept.is_some_and(|kept| kept <= over) {
            disk()?.delete(&draft).await?;
        }
    }
    Ok(())
}
