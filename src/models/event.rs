use laravel::model::model;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum EventKind {
    Gap,
    RelayOff,
    PlugRestarted,
    AddressChanged,
    WrongDevice,
    DeviceDisabled,
    DeviceEnabled,
    ClockAdjusted,
    StorageLow,
}

/// Why a gap happened, in the words the owner reads (spec 001).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum GapCause {
    ServerStopped,
    ServerOffline,
    RouterUnreachable,
    PlugUnreachable,
    PlugError,
    AuthFailed,
    PlugRestarted,
}

/// A witness event. The store refuses deletes and every update except closing an open event
/// (`ended_ms`, `cause`, `detail`).
#[model]
pub struct Event {
    pub id: i64,
    pub shop_id: i64,
    pub device_id: Option<i64>,
    pub machine_id: Option<i64>,
    pub kind: EventKind,
    pub cause: Option<GapCause>,
    pub started_ms: i64,
    pub ended_ms: Option<i64>,
    #[default]
    pub detail: String,
    pub actor_user_id: Option<i64>,
}
