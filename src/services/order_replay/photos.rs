use super::{OrderNow, Stage};
use crate::models::SoldItem;

/// A part of an order whose work starts on its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OrderPart {
    Laundry,
    /// The tracked services.
    Services,
}

impl OrderPart {
    /// None for an item of `bought` that the queue does not follow.
    fn of(item: &SoldItem, bought: &[SoldItem]) -> Option<Self> {
        if item.kind.machine().is_some() {
            Some(Self::Laundry)
        } else {
            item.is_followed(bought).then_some(Self::Services)
        }
    }
}

impl OrderNow {
    /// Whether the photos of `item`, one of what was `bought`, can still be changed.
    pub fn takes_photos_of(&self, item: &SoldItem, bought: &[SoldItem]) -> bool {
        OrderPart::of(item, bought).is_some_and(|part| self.photos_open(part))
    }

    /// Whether the photos of what is in `part` can still be changed: until its work starts (021 AS4-15).
    pub fn photos_open(&self, part: OrderPart) -> bool {
        let stage = |part: &Option<super::PartNow>| part.as_ref().map(|part| part.stage);
        match part {
            OrderPart::Laundry => {
                let not_released = stage(&self.laundry).is_some_and(|s| s != Stage::Released);
                not_released && self.runs.iter().all(|run| run.put_in.is_none())
            }
            OrderPart::Services => stage(&self.services) == Some(Stage::ToDo),
        }
    }
}
