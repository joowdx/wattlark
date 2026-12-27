//! What each variant uses (027 US1): its own amount of the products that the item has.

use laravel::str::Uuid;

use super::saving::Save;
use super::steps::{Step, Steps};
use crate::actions::item_uses;
use crate::models::CatalogueItem;

impl Save<'_> {
    pub(super) async fn check_uses(&self, steps: &Steps) -> laravel::Result<()> {
        let wanted = self.shared.uses.as_deref().unwrap_or_default();
        let sent: Vec<usize> = steps.rows.iter().filter_map(|step| step.at).collect();
        item_uses::check(self.shop, self.kind, wanted, &sent).await
    }

    /// What was sent for `item`. Without that it keeps its own, and a new variant gets what `like`
    /// has.
    pub(super) async fn uses(
        &self,
        item: &CatalogueItem,
        step: &Step,
        like: Uuid,
    ) -> laravel::Result<()> {
        let sent = self.shared.uses.as_ref();
        let sent = sent.map(|wanted| item_uses::of(wanted, step.at));
        item_uses::save(self.actor, item, sent, like, self.now_ms).await
    }
}
