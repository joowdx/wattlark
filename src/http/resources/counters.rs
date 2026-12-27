//! What the Counter page shows (011 contracts/routes.md): the items on sale, with what is left of
//! each product, and the payment methods to choose from besides cash.

use laravel::str::Uuid;
use serde::Serialize;

use super::item_uses::LeftOutPart;
use super::{
    FamilyResource, MoneyResource, OfferResource, PartResource, UsedProduct, VariantResource,
};
use crate::models::{
    Asks, CatalogueItem, ItemKind, PaymentCode, PaymentMethodVersion, Shop, StockEntry,
};
use crate::services::offers::Offers;
use crate::support::Money;
use crate::support::payment_qr::CodeKind;

#[derive(Debug, Serialize)]
pub struct CounterItem {
    pub id: Uuid,
    pub name: String,
    pub kind: ItemKind,
    /// None for a product that is Not sold, which is here for the warning only (027).
    pub price: Option<MoneyResource>,
    /// The picture of a product or service.
    pub icon: Option<String>,
    pub colour: Option<i64>,
    /// These three are set for products only.
    pub unit: Option<String>,
    pub on_hand: Option<i64>,
    pub low: Option<bool>,
    /// What is in a package now; not on the other kinds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parts: Option<Vec<PartResource>>,
    /// What one sold uses (027).
    pub uses: Vec<UsedProduct>,
    /// What a package leaves out of what its parts use (027).
    pub left_out: Vec<LeftOutPart>,
    #[serde(flatten)]
    pub offer: OfferResource,
    #[serde(flatten)]
    pub variant: VariantResource,
    pub asks_photo: Asks,
    pub asks_name: Asks,
    pub tracked: bool,
}

impl CounterItem {
    /// With the items that some of them are variants of.
    pub async fn for_shop(shop: &Shop) -> laravel::Result<(Vec<Self>, Vec<FamilyResource>)> {
        let on_hand = StockEntry::on_hand_all(shop.id).await?;
        let items = CatalogueItem::on_sale_and_supplies(shop.id).await?;
        let offers = Offers::of(shop.id).await?;
        let mut parts = PartResource::of_packages(items.iter().map(|(i, _)| i)).await?;
        let mut uses = UsedProduct::of_items(items.iter().map(|(i, _)| i)).await?;
        let all = items.iter().map(|(item, _)| item);
        let mut left_out = LeftOutPart::of_packages(all, &uses).await?;
        let families = offers.families.among(items.iter().map(|(i, _)| i));
        let items = items.into_iter().map(|(item, price)| {
            let left = item
                .kind
                .stocked()
                .then(|| on_hand.get(&item.id).copied().unwrap_or(0));
            Self {
                parts: parts.remove(&item.id),
                uses: uses.remove(&item.id).unwrap_or_default(),
                left_out: left_out.remove(&item.id).unwrap_or_default(),
                offer: OfferResource::new(&item, &offers),
                variant: VariantResource::new(&item, &offers.families),
                asks_photo: item.asks_photo,
                asks_name: item.asks_name,
                tracked: item.tracked,
                low: left.map(|units| item.is_low(units)),
                on_hand: left,
                price: price
                    .map(|price| MoneyResource::new(Money(price.price_minor), &shop.currency)),
                id: item.id,
                kind: item.kind,
                icon: item.icon,
                colour: item.colour,
                unit: item.unit,
                name: item.name,
            }
        });
        Ok((items.collect(), FamilyResource::list(families)))
    }
}

#[derive(Debug, Serialize)]
pub struct CounterMethod {
    pub id: Uuid,
    /// What a sale names: the method as this page showed it.
    pub version_id: Uuid,
    pub name: String,
    pub asks_reference: bool,
    /// Shown in place of a code; None exactly when there is one.
    pub number: Option<String>,
    pub code: Option<CounterCode>,
}

/// Whom a method's code pays, for the card that shows it.
#[derive(Debug, Serialize)]
pub struct CounterCode {
    pub kind: CodeKind,
    pub account_name: Option<String>,
    pub full_name: Option<String>,
    /// None until the owner tried it.
    pub takes_amount: Option<bool>,
}

impl CounterMethod {
    pub async fn for_shop(shop: &Shop) -> laravel::Result<Vec<Self>> {
        let versions = PaymentMethodVersion::on_offer(shop.id).await?;
        let codes = PaymentCode::of_versions(&versions).await?;
        let methods = versions.into_iter().map(|v| Self {
            id: v.method_id,
            version_id: v.id,
            name: v.name,
            asks_reference: v.asks_reference,
            number: v.number,
            code: v
                .code_id
                .and_then(|id| codes.get(&id))
                .map(|code| CounterCode {
                    kind: code.kind,
                    account_name: code.account_name.clone(),
                    full_name: v.full_name,
                    takes_amount: v.takes_amount,
                }),
        });
        Ok(methods.collect())
    }
}
