use std::path::PathBuf;

use crate::services::storage::FreeSpace;

/// Free space on the file system holding `path`, for unprivileged writes.
pub struct DiskFreeSpace(pub PathBuf);

impl FreeSpace for DiskFreeSpace {
    fn free_bytes(&self) -> std::io::Result<u64> {
        let s = nix::sys::statvfs::statvfs(&self.0)?;
        #[allow(clippy::useless_conversion)] // the field types differ between platforms
        Ok(u64::from(s.blocks_available()).saturating_mul(u64::from(s.fragment_size())))
    }
}
