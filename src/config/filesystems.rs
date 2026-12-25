use laravel::config::filesystems::{Filesystems, LocalDisk};
use laravel::config::{self, Env};

use super::Wattlark;

/// Photos of receipts (015 research R13) and of what customers left (021 research R17). Not mounted:
/// they are shown only through addresses with a policy.
#[config::section]
fn filesystems(env: &Env) -> Filesystems {
    let mut filesystems = Filesystems::from_env(env);
    let wattlark = Wattlark::from_env(env);
    filesystems.add_disk("receipts", LocalDisk::new(wattlark.photos_dir()));
    let service_photos = LocalDisk::new(wattlark.service_photos_dir());
    filesystems.add_disk("service-photos", service_photos);
    filesystems
}
