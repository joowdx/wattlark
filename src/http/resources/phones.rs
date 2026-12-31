use laravel::str::Uuid;
use serde::Serialize;

use crate::models::{MissingRecords, Phone, PhoneStretch};
use crate::services::tablet_contact;
use crate::support::app_version::name_of;
use crate::support::now_ms;

#[derive(Debug, Serialize)]
pub struct PhoneRow {
    pub id: Uuid,
    pub name: String,
    pub enrolled_ms: i64,
    pub last_seen_ms: Option<i64>,
    pub online: bool,
    /// Records waiting on it at its last contact.
    pub waiting: i64,
    pub app_version: Option<i64>,
    pub app_name: Option<String>,
    /// The server has a newer app for it (031 AS3-1).
    pub update_ready: bool,
    pub revoked_ms: Option<i64>,
    pub missing: Vec<MissingRecords>,
    /// The last times it was away, newest first.
    pub offline: Vec<OfflineTime>,
    /// Its records whose time is not certain.
    pub uncertain: i64,
}

#[derive(Debug, Serialize)]
pub struct OfflineTime {
    pub from_ms: i64,
    pub to_ms: i64,
}

/// A tablet that is offline and may still bring records, shared with every page.
#[derive(Debug, Serialize)]
pub struct OfflineDevice {
    pub name: String,
    pub last_seen_ms: Option<i64>,
    pub waiting: i64,
}

impl OfflineDevice {
    pub async fn of(shop: Uuid) -> laravel::Result<Vec<Self>> {
        let away = tablet_contact::may_bring_more(shop, now_ms()).await?;
        Ok(away
            .into_iter()
            .map(|phone| Self {
                name: phone.name,
                last_seen_ms: phone.last_seen_ms,
                waiting: phone.waiting,
            })
            .collect())
    }
}

impl PhoneRow {
    pub fn new(
        phone: Phone,
        missing: Vec<MissingRecords>,
        away: Vec<PhoneStretch>,
        uncertain: i64,
        offered: Option<i64>,
        now_ms: i64,
    ) -> Self {
        let behind = phone
            .app_version
            .zip(offered)
            .is_some_and(|(has, offered)| has < offered);
        let update_ready = behind && !phone.is_revoked();
        let offline = away.iter().map(|s| OfflineTime {
            from_ms: s.from_ms,
            to_ms: s.to_ms,
        });
        Self {
            online: phone.is_online(now_ms),
            waiting: phone.waiting,
            offline: offline.collect(),
            uncertain,
            id: phone.id,
            name: phone.name,
            enrolled_ms: phone.enrolled_ms,
            last_seen_ms: phone.last_seen_ms,
            app_version: phone.app_version,
            app_name: phone.app_version.map(name_of),
            update_ready,
            revoked_ms: phone.revoked_ms,
            missing,
        }
    }
}

/// Flashed once after the owner makes a code (010 AS7-1); never stored as a prop.
#[derive(Debug, Serialize)]
pub struct EnrolmentShown {
    pub phone_name: String,
    pub code: String,
    pub expires_ms: i64,
    pub link: String,
    pub qr_svg: String,
}
