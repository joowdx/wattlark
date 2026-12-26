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
    MeterUnreachable(String),
    /// The meter answers on the network, so the failure is in its API (`meter_error`).
    MeterAnswers(String),
}

impl Diagnosis {
    pub fn cause(&self) -> GapCause {
        match self {
            Self::ServerOffline(_) => GapCause::ServerOffline,
            Self::RouterUnreachable(_) => GapCause::RouterUnreachable,
            Self::MeterUnreachable(_) => GapCause::MeterUnreachable,
            Self::MeterAnswers(_) => GapCause::MeterError,
        }
    }

    pub fn detail(&self) -> &str {
        match self {
            Self::ServerOffline(d)
            | Self::RouterUnreachable(d)
            | Self::MeterUnreachable(d)
            | Self::MeterAnswers(d) => d,
        }
    }
}

#[async_trait]
pub trait NetDiag: Send + Sync + 'static {
    /// Diagnoses a network-level poll failure for the meter at `meter_ip` (None: address unknown).
    async fn diagnose(&self, meter_ip: Option<&str>) -> Diagnosis;
}
