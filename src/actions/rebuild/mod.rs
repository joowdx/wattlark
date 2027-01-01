//! A new database for a shop whose tables changed (017 US3): what the owner set up and enrolled
//! goes on, everything that happened stays in a copy.

pub mod carried;
pub mod copy;
mod first_entries;
mod left_out;
pub mod new_file;
mod old_names;
mod queues;
pub mod survey;
pub mod swap;
mod used;

use std::path::PathBuf;

use laravel::str::Uuid;

use crate::support::instance_lock::{InstanceLock, LockError};
use crate::support::now_ms;
use survey::Survey;

/// Where the shop's data and the program are.
pub struct Places {
    pub database: PathBuf,
    /// The master key.
    pub key: PathBuf,
    /// The folder of the certificate and its key.
    pub identity: PathBuf,
    /// The folders of photos: those of receipts and those of services.
    pub photos: Vec<PathBuf>,
    /// The folder that the copy is made in.
    pub data: PathBuf,
    /// The server holds it while it runs.
    pub lock: PathBuf,
    /// This program, which makes the tables of a new file.
    pub program: PathBuf,
}

/// A rebuild that may go on, once the owner has seen what it does.
pub struct Rebuild {
    places: Places,
    /// What it will keep and leave out.
    pub survey: Survey,
    /// The folder that the copy will be made in.
    pub copy: PathBuf,
    /// No server can start until this is dropped.
    _lock: InstanceLock,
}

pub struct Done {
    /// Why photos that are in the copy are still in the shop's data too, one for each folder.
    pub photos_left: Vec<String>,
}

impl Rebuild {
    /// Reads the shop's data. An error says why it cannot be rebuilt as it is.
    pub async fn prepare(places: Places) -> laravel::Result<Self> {
        let lock = InstanceLock::acquire(&places.lock).map_err(|e| match e {
            LockError::Held(_) => laravel::Error::msg("Stop the server first."),
            LockError::Open(..) => e.into(),
        })?;
        let now_ms = now_ms();
        let survey = survey::read(&places.database, now_ms).await?;
        let Some(shop) = survey.shops.first() else {
            return Err(laravel::Error::msg("There is no shop in the data."));
        };
        Ok(Self {
            copy: copy::folder(&places, &shop.time_zone, now_ms)?,
            places,
            survey,
            _lock: lock,
        })
    }

    /// Does it by order of `owner`. After an error the shop's data is as it was.
    pub async fn run(&self, owner: Uuid) -> laravel::Result<Done> {
        copy::make(&self.places, &self.copy).await?;
        let new = new_file::make(&self.places, &self.copy, owner, now_ms()).await?;
        if let Err(why) = swap::swap(&new, &self.places.database).await {
            new_file::remove(&new)?;
            return Err(why);
        }
        let left = self.places.photos.iter().filter_map(|photos| {
            let removed = swap::remove_photos(photos, &copy::photos_in(&self.copy, photos));
            let why = removed.err()?;
            let photos = photos.display();
            Some(format!("Not all photos in {photos} were removed: {why}."))
        });
        Ok(Done {
            photos_left: left.collect(),
        })
    }
}
