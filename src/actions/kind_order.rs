//! The order in which the kinds of items are sold and listed (028 US6), one for the whole shop.

use laravel::model::update;
use laravel::str::Uuid;
use serde_json::json;

use super::{Refusal, queues};
use crate::models::{ItemKind, Shop};
use crate::support::transaction;

/// Puts the kinds of `shop` in the order of `kinds`, which has all of them.
pub async fn save(actor: Uuid, shop: &Shop, kinds: &[ItemKind]) -> laravel::Result<()> {
    let all = ItemKind::AT_FIRST;
    if kinds.len() != all.len() || !all.iter().all(|kind| kinds.contains(kind)) {
        let message = "The order needs all five kinds, each once.";
        return Err(Refusal::lacking("invalid", "kinds", message));
    }
    transaction::write(async || {
        let was = Shop::find_or_fail(shop.id).await?.kinds();
        if was == kinds {
            return Ok(());
        }
        let codes: Vec<&str> = kinds.iter().map(|kind| kind.code()).collect();
        update!(Shop::query().filter(Shop::id.eq(shop.id)) {
            kind_order: Some(codes.join(",")),
        })
        .await?;
        queues::record(actor, shop.id, json!({ "kinds": kinds, "was": was })).await
    })
    .await
}
