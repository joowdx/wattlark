//! One sample from a metering device (data-model.md readings).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Reading {
    pub ts_ms: i64,
    pub power_w: f64,
    pub voltage_v: Option<f64>,
    pub current_a: Option<f64>,
    pub relay_on: bool,
    /// Seconds the relay has been on, as reported by the plug (research.md R2). Not stored.
    #[serde(skip)]
    pub on_time_s: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum ReadingError {
    #[error("power must be a finite number ≥ 0, got {0}")]
    Power(f64),
    #[error("{0} must be a finite number ≥ 0")]
    Field(&'static str),
}

impl Reading {
    pub fn new(
        ts_ms: i64,
        power_w: f64,
        voltage_v: Option<f64>,
        current_a: Option<f64>,
        relay_on: bool,
        on_time_s: Option<u64>,
    ) -> Result<Self, ReadingError> {
        if !power_w.is_finite() || power_w < 0.0 {
            return Err(ReadingError::Power(power_w));
        }
        for (name, v) in [("voltage", voltage_v), ("current", current_a)] {
            if let Some(v) = v
                && (!v.is_finite() || v < 0.0)
            {
                return Err(ReadingError::Field(name));
            }
        }
        Ok(Self {
            ts_ms,
            power_w,
            voltage_v,
            current_a,
            relay_on,
            on_time_s,
        })
    }
}
