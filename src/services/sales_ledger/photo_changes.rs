//! The entry data of a photo changed after its sale (021 FR-028).

use serde_json::{Value, json};

use crate::models::{ServicePhoto, ServicePhotoChange};

/// `removed` is the photo that went, and `added` the one that came.
pub fn photo_change_data(
    change: &ServicePhotoChange,
    removed: Option<&ServicePhoto>,
    added: Option<&ServicePhoto>,
) -> Value {
    json!({
        "order_id": change.order_id,
        "sale_id": change.sale_id,
        "sale_line_id": change.sale_line_id,
        "sale_part_id": change.sale_part_id,
        "piece": change.piece,
        "change": change.change,
        "removed": removed.map(|photo| json!({ "id": photo.id, "sha256": photo.sha256 })),
        "added": added.map(|photo| json!({
            "id": photo.id,
            "sha256": photo.sha256,
            "position": photo.position,
            "taken_ms": photo.taken_ms,
        })),
        "user_id": change.user_id,
        "phone_id": change.phone_id,
        "ts_ms": change.ts_ms,
        "arrived_ms": change.arrived_ms,
        "time_certain": change.time_certain,
        "submit_key": change.submit_key,
    })
}
