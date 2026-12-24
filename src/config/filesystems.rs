use laravel::config::filesystems::{Filesystems, LocalDisk};
use laravel::config::{self, Env};

use super::Wattlark;

/// Photos of receipts (015 research R13). Not mounted: they are shown only through addresses with a
/// policy.
#[config::section]
fn filesystems(env: &Env) -> Filesystems {
    let mut filesystems = Filesystems::from_env(env);
    let photos = std::path::Path::new(&Wattlark::from_env(env).data_dir).join("receipt-photos");
    filesystems.add_disk("receipts", LocalDisk::new(photos));
    filesystems
}
