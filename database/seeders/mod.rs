use laravel::db::seeder;

mod lab_recordings;

pub use lab_recordings::{import as import_lab_recordings, lab_recordings};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    Ok(())
}
