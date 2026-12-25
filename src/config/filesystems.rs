use laravel::config::filesystems::{Filesystems, LocalDisk};
use laravel::config::{self, Env};

use super::Wattlark;

/// Photos of receipts (015 research R13). Not mounted: they are shown only through addresses with a
/// policy.
#[config::section]
fn filesystems(env: &Env) -> Filesystems {
    let mut filesystems = Filesystems::from_env(env);
    let photos = LocalDisk::new(Wattlark::from_env(env).photos_dir());
    filesystems.add_disk("receipts", photos);
    filesystems
}
