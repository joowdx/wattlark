//! The new database takes the place of the live one, and the photos that were copied go.

use std::fs::{self, File};
use std::io::{self, ErrorKind};
use std::path::Path;

use crate::services::photo_drafts;
use crate::support::data_file;

/// Puts the file at `new` where the live one is. An error leaves both where they are.
pub async fn swap(new: &Path, live: &Path) -> laravel::Result<()> {
    if !data_file::put_journal_away(live).await? {
        return Err(laravel::Error::msg(
            "Another program has the shop's data open.",
        ));
    }
    fs::set_permissions(new, fs::metadata(live)?.permissions())?;
    File::open(new)?.sync_all()?;
    fs::rename(new, live)?;
    // Done, whatever this says: without it the disk only writes the new name a little later.
    let _ = File::open(live.parent().unwrap_or(live)).and_then(|folder| folder.sync_all());
    Ok(())
}

/// Removes from `live` every file that is in `copy`, and the drafts, which are not.
pub fn remove_photos(live: &Path, copy: &Path) -> io::Result<()> {
    match fs::remove_dir_all(live.join(photo_drafts::FOLDER)) {
        Err(e) if e.kind() != ErrorKind::NotFound => Err(e),
        _ => remove_copied(live, copy),
    }
}

fn remove_copied(live: &Path, copy: &Path) -> io::Result<()> {
    if !copy.exists() {
        return Ok(());
    }
    for entry in fs::read_dir(copy)? {
        let entry = entry?;
        let (live, copy) = (live.join(entry.file_name()), entry.path());
        if entry.file_type()?.is_dir() {
            remove_copied(&live, &copy)?;
        } else if let Err(e) = fs::remove_file(live)
            && e.kind() != ErrorKind::NotFound
        {
            return Err(e);
        }
    }
    Ok(())
}
