use laravel::str::Uuid;
use serde::Serialize;

use crate::models::{CatalogueItem, ItemKind, SoldAs, Way};
use crate::services::offers::Offers;

/// How an item is sold and what it offers now (024), beside what else is said about it.
#[derive(Clone, Debug, Serialize)]
pub struct OfferResource<A = OfferedAddOn> {
    /// These two are of a product or a service.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sold: Option<SoldAs>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub one_only: Option<bool>,
    /// In the owner's order; a product has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub add_ons: Option<Vec<A>>,
}

/// An add-on where it is taken. With a value in `not_for`, this variant cannot have it (025).
#[derive(Clone, Debug, Serialize)]
pub struct OfferedAddOn {
    pub id: Uuid,
    pub not_for: Vec<Uuid>,
}

impl OfferResource {
    /// For who sells `item`.
    pub fn new(item: &CatalogueItem, offers: &Offers) -> Self {
        let has = offers.families.values(item.id);
        Self::with(item, offers, |add_on| {
            let mut not_for = offers.not_for(item, add_on);
            not_for.retain(|value| has.contains(value));
            OfferedAddOn {
                id: add_on,
                not_for,
            }
        })
    }
}

impl<A> OfferResource<A> {
    pub fn with(item: &CatalogueItem, offers: &Offers, of: impl Fn(Uuid) -> A) -> Self {
        let way = Way::settable(item.kind).then(|| offers.way(item));
        let add_ons = || offers.by(item.id).iter().map(|i| of(i.id)).collect();
        Self {
            sold: way.map(|way| way.sold),
            one_only: way.map(|way| way.one_only),
            add_ons: (item.kind != ItemKind::Product).then(add_ons),
        }
    }
}
