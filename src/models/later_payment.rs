use laravel::model::model;
use laravel::str::Uuid;

use crate::models::{Payment, RefSource};

/// Money taken for a sale that was to be paid later (014 research R10). Never changed or deleted;
/// a mistake is undone. The payment fields follow the rules of `Sale`.
#[model]
pub struct LaterPayment {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub sale_id: Uuid,
    /// The shift that took the money; None for the owner's on the web with none open.
    pub shift_id: Option<Uuid>,
    pub payment: Payment,
    pub payment_version_id: Option<Uuid>,
    pub payment_ref: Option<String>,
    pub ref_source: Option<RefSource>,
    pub ref_read: Option<String>,
    pub photo_sha256: Option<String>,
    pub amount_read_minor: Option<i64>,
    pub amount_minor: i64,
    pub user_id: Uuid,
    pub ts_ms: i64,
    pub arrived_ms: i64,
    pub time_certain: bool,
    pub phone_id: Option<Uuid>,
    pub submit_key: String,
}
