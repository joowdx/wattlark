//! Whether the audit chain last verified. While it is broken, configuration writes are refused
//! (001 FR-016); the owner sees why on the System page.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::models::{AuditEntry, ChainStatus};
use crate::services::sales_ledger;
use crate::support::transaction;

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

    /// Walks the whole chain, then checks the POS rows against it, and remembers the result. Both
    /// read one snapshot: a sale saved in between would look unrecorded.
    pub async fn verify(&self) -> laravel::Result<ChainStatus> {
        let status = transaction::read(async || {
            let chain = AuditEntry::verify_chain().await?;
            if !matches!(chain, ChainStatus::Intact { .. }) {
                return Ok(chain);
            }
            Ok(sales_ledger::check().await?.unwrap_or(chain))
        })
        .await?;
        let intact = matches!(status, ChainStatus::Intact { .. });
        if !intact {
            tracing::error!(?status, "AUDIT CHAIN BROKEN");
        }
        self.0.store(intact, Ordering::SeqCst);
        Ok(status)
    }
}
