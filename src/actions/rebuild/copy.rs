//! The copy of all of the shop's data, made before anything is changed.

use std::fs::{self, DirBuilder, File};
use std::io;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};

use laravel::db;

use super::Places;
use crate::services::photo_drafts;
use crate::support::{data_file, shop_time};

/// The database in a copy.
pub const DATABASE: &str = "wattlark.db";

/// The folder for a copy made at `now_ms`, named by the shop's clock.
pub fn folder(places: &Places, zone: &str, now_ms: i64) -> laravel::Result<PathBuf> {
    let time = shop_time::local_text(now_ms, zone)?;
    let time = time.replace(['-', ':'], "").replace('T', "-");
    Ok(places.data.join(format!("before-rebuild-{time}")))
}

/// Copies everything to `folder`, which is not there yet. An error leaves no folder behind.
pub async fn make(places: &Places, folder: &Path) -> laravel::Result<()> {
    let made = DirBuilder::new().mode(0o700).create(folder);
    made.map_err(|e| failed(folder, e))?;
    let copied = match copy_files(places, folder) {
        Ok(()) => copy_database(&places.database, &folder.join(DATABASE)).await,
        Err(why) => Err(why),
    };
    if copied.is_err() {
        fs::remove_dir_all(folder)?;
    }
    copied
}

fn copy_files(places: &Places, folder: &Path) -> laravel::Result<()> {
    copy_file(&places.key, &folder.join("master.key"))?;
    let identity = folder.join("tls");
    fs::create_dir(&identity)?;
    for name in ["cert.pem", "key.pem"] {
        copy_file(&places.identity.join(name), &identity.join(name))?;
    }
    for photos in places.photos.iter().filter(|photos| photos.exists()) {
        copy_folder(photos, &photos_in(folder, photos))?;
    }
    Ok(())
}

/// Where the copy in `folder` has the photos of the shop's folder `photos`.
pub fn photos_in(folder: &Path, photos: &Path) -> PathBuf {
    folder.join(photos.file_name().unwrap_or_default())
}

/// All but what the owner chose for a sale that was not made (021 research R9).
fn copy_folder(from: &Path, to: &Path) -> laravel::Result<()> {
    fs::create_dir(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        if entry.file_name() == photo_drafts::FOLDER {
            continue;
        }
        let (from, to) = (entry.path(), to.join(entry.file_name()));
        if entry.file_type()?.is_dir() {
            copy_folder(&from, &to)?;
        } else {
            copy_file(&from, &to)?;
        }
    }
    Ok(())
}

/// On the disk itself before it returns: the original may be removed after it.
fn copy_file(from: &Path, to: &Path) -> laravel::Result<()> {
    let copied = fs::copy(from, to).and_then(|_| File::open(to)?.sync_all());
    copied.map_err(|e| failed(from, e))
}

/// One moment of the database, with what its journal still held.
async fn copy_database(from: &Path, to: &Path) -> laravel::Result<()> {
    data_file::reading(from, async || {
        let to = to.display().to_string();
        db::query!("VACUUM INTO {to}").statement().await?;
        Ok(())
    })
    .await?;
    File::open(to)?.sync_all()?;
    Ok(())
}

fn failed(path: &Path, why: io::Error) -> laravel::Error {
    laravel::Error::msg(format!("No copy was made: {}: {why}.", path.display()))
}
