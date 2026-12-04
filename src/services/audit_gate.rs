//! Whether the audit chain last verified. While it is broken, configuration writes are refused
//! (001 FR-016); the owner sees why on the System page.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::models::{AuditEntry, ChainStatus};

#[derive(Clone)]
pub struct AuditGate(Arc<AtomicBool>);

impl Default for AuditGate {
    fn default() -> Self {
        Self::new(true)
    }
}

impl AuditGate {
    pub fn new(ok: bool) -> Self {
        Self(Arc::new(AtomicBool::new(ok)))
    }

    pub fn ok(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }

    /// Walks the whole chain and remembers the result.
    pub async fn verify(&self) -> laravel::Result<ChainStatus> {
        let status = AuditEntry::verify_chain().await?;
        let intact = matches!(status, ChainStatus::Intact { .. });
        if !intact {
            tracing::error!(?status, "AUDIT CHAIN BROKEN");
        }
        self.0.store(intact, Ordering::SeqCst);
        Ok(status)
    }
}
