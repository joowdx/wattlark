use laravel::str::Uuid;
use serde::Serialize;

use crate::models::{MissingRecords, Phone};

#[derive(Debug, Serialize)]
pub struct PhoneRow {
    pub id: Uuid,
    pub name: String,
    pub enrolled_ms: i64,
    pub last_seen_ms: Option<i64>,
    pub app_version: Option<i64>,
    pub revoked_ms: Option<i64>,
    pub missing: Vec<MissingRecords>,
}

impl PhoneRow {
    pub fn new(phone: Phone, missing: Vec<MissingRecords>) -> Self {
        Self {
            id: phone.id,
            name: phone.name,
            enrolled_ms: phone.enrolled_ms,
            last_seen_ms: phone.last_seen_ms,
            app_version: phone.app_version,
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
