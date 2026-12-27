//! What a new variant has alike with the present ones (025 research R3).

use super::saving::Save;
use super::{Row, Shared};
use crate::actions::item_asks::AskedChanges;
use crate::actions::item_pictures;
use crate::actions::item_ways::WayChanges;
use crate::models::{ItemKind, ItemWays};

impl Save<'_> {
    /// What a new variant has: as sent, and else as the present ones.
    pub(super) async fn shared_by_all(&self, rows: &[Row]) -> laravel::Result<Shared> {
        let mut shared = self.shared.clone();
        let Some((item, _)) = rows.first() else {
            if shared.colour.is_none() {
                shared.colour = item_pictures::starting_colour(self.shop, self.kind).await?;
            }
            return Ok(shared);
        };
        let way = ItemWays::of([item.id]).await?.now(item);
        shared.unit = shared.unit.or(item.unit.clone());
        shared.pack = shared.pack.or(Some(item.pack().map(Into::into)));
        shared.icon = shared.icon.or(item.icon.clone());
        shared.colour = shared.colour.or(item.colour);
        shared.way = WayChanges {
            sold: shared.way.sold.or(Some(way.sold)),
            one_only: shared.way.one_only.or(Some(way.one_only)),
        };
        if self.kind == ItemKind::Service {
            let sent = shared.asked.tracked.is_some() || shared.asked.queue.is_some();
            let queue = item.queue_id.filter(|_| !sent).map(Some);
            shared.asked = AskedChanges {
                photo: shared.asked.photo.or(Some(item.asks_photo)),
                name: shared.asked.name.or(Some(item.asks_name)),
                tracked: shared.asked.tracked.or(Some(item.tracked)),
                queue: shared.asked.queue.or(queue),
            };
        }
        Ok(shared)
    }
}
