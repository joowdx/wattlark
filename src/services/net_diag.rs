//! Why did a poll fail? The recorder asks a [`NetDiag`] to name a gap's cause. The real one is
//! `support::os_net_diag`; tests script `support::fake::FakeNetDiag`.

use async_trait::async_trait;

use crate::models::GapCause;

/// The result of a diagnosis, each with a human-readable detail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Diagnosis {
    /// The server has no route or gateway: its own network is down.
    ServerOffline(String),
    RouterUnreachable(String),
    PlugUnreachable(String),
    /// The plug answers on the network, so the failure is in its API (`plug_error`).
    PlugAnswers(String),
}

impl Diagnosis {
    pub fn cause(&self) -> GapCause {
        match self {
            Self::ServerOffline(_) => GapCause::ServerOffline,
            Self::RouterUnreachable(_) => GapCause::RouterUnreachable,
            Self::PlugUnreachable(_) => GapCause::PlugUnreachable,
            Self::PlugAnswers(_) => GapCause::PlugError,
        }
    }

    pub fn detail(&self) -> &str {
        match self {
            Self::ServerOffline(d)
            | Self::RouterUnreachable(d)
            | Self::PlugUnreachable(d)
            | Self::PlugAnswers(d) => d,
        }
    }
}

#[async_trait]
pub trait NetDiag: Send + Sync + 'static {
    /// Diagnoses a network-level poll failure for the plug at `plug_ip` (None: address unknown).
    async fn diagnose(&self, plug_ip: Option<&str>) -> Diagnosis;
}
