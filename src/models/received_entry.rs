use laravel::model::model;
use laravel::str::Uuid;

/// The owner's tick that a payment is in the shop's account, or its taking away (026 US3). The latest
/// one counts.
#[model]
pub struct ReceivedEntry {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub sale_id: Uuid,
    /// The `LaterPayment`; None for a sale paid at once.
    pub payment_id: Option<Uuid>,
    pub received: bool,
    pub user_id: Uuid,
    pub ts_ms: i64,
}
