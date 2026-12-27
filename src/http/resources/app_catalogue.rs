//! The attendant API's catalogue and machine shapes (010 attendant-api.md "Shapes").

use std::collections::HashMap;

use laravel::str::Uuid;
use serde::Serialize;

use super::item_uses::LeftOutPart;
use super::{
    AppShopIcon, FamilyResource, OfferResource, PartResource, QueueResource, UsedProduct,
    VariantResource,
};
use crate::actions::machine_statuses::{StatusCode, StoredCycles};
use crate::actions::meter_states::{self, MeterState};
use crate::models::{
    Asks, CatalogueItem, ItemKind, ItemPrice, Machine, MachineKind, Pack, Shop, StockEntry,
};
use crate::services::ChannelLive;
use crate::services::offers::Offers;

/// `GET /catalogue`: active items at their current price, products with their stock (AS1-4), and those
/// that are Not sold, which the items on sale can use (027).
#[derive(Debug, Serialize)]
pub struct AppCatalogue {
    pub families: Vec<FamilyResource>,
    /// The kinds in the owner's order, in which the items come too (028).
    pub kinds: Vec<ItemKind>,
    /// All queues of the shop, also those that were removed.
    pub queues: Vec<QueueResource>,
    pub items: Vec<AppItem>,
    pub machines: Vec<AppMachine>,
    pub shop_icon: Option<AppShopIcon>,
}

#[derive(Debug, Serialize)]
pub struct AppItem {
    pub id: Uuid,
    pub name: String,
    pub kind: ItemKind,
    /// None for a product that is Not sold (027).
    pub price_minor: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on_hand: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub low: Option<bool>,
    /// The level at which the app itself marks it low while offline (010 AS2-4).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub low_stock: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub below_zero: Option<bool>,
    /// What a product comes in (027).
    pub pack: Option<Pack>,
    /// The picture that the owner chose; a machine's service has none (016 US5).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub colour: Option<i64>,
    /// What its sale asks for, and whether the queue follows it (021).
    pub asks_photo: Asks,
    pub asks_name: Asks,
    pub tracked: bool,
    /// The queue that it goes to (028).
    pub queue_id: Option<Uuid>,
    #[serde(flatten)]
    pub offer: OfferResource,
    #[serde(flatten)]
    pub variant: VariantResource,
    /// What one sold uses (027).
    pub uses: Vec<UsedProduct>,
    /// What is in a package now.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parts: Option<Vec<PartResource>>,
    /// What a package leaves out of what its parts use (027).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub left_out: Option<Vec<LeftOutPart>>,
}

#[derive(Debug, Serialize)]
pub struct AppMachine {
    pub id: Uuid,
    pub name: String,
    pub kind: MachineKind,
}

impl AppCatalogue {
    pub async fn load(shop: &Shop) -> laravel::Result<Self> {
        let on_hand = StockEntry::on_hand_all(shop.id).await?;
        let items = CatalogueItem::on_sale_and_supplies(shop.id).await?;
        let offers = Offers::of(shop.id).await?;
        let mut parts = PartResource::of_packages(items.iter().map(|(i, _)| i)).await?;
        let mut uses = UsedProduct::of_items(items.iter().map(|(i, _)| i)).await?;
        let all = items.iter().map(|(item, _)| item);
        let mut left_out = LeftOutPart::of_packages(all, &uses).await?;
        let families = offers.families.among(items.iter().map(|(i, _)| i));
        let items = items
            .into_iter()
            .map(|(item, price)| {
                let parts = parts.remove(&item.id);
                let uses = uses.remove(&item.id).unwrap_or_default();
                let left_out = left_out.remove(&item.id).unwrap_or_default();
                let units = item
                    .kind
                    .stocked()
                    .then(|| on_hand.get(&item.id).copied().unwrap_or(0));
                let offer = OfferResource::new(&item, &offers);
                let variant = VariantResource::new(&item, &offers.families);
                AppItem::new(
                    item,
                    price.as_ref(),
                    units,
                    (offer, variant),
                    (uses, left_out),
                    parts,
                )
            })
            .collect();
        let machines = Machine::listed(shop.id)
            .await?
            .into_iter()
            .filter(|m| m.active)
            .map(|m| AppMachine {
                id: m.id,
                name: m.name,
                kind: m.kind,
            })
            .collect();
        Ok(Self {
            families: FamilyResource::list(families),
            kinds: shop.kinds(),
            queues: QueueResource::all_of(shop.id).await?,
            items,
            machines,
            shop_icon: AppShopIcon::of(shop.id).await?,
        })
    }
}

impl AppItem {
    fn new(
        item: CatalogueItem,
        price: Option<&ItemPrice>,
        on_hand: Option<i64>,
        (offer, variant): (OfferResource, VariantResource),
        (uses, left_out): (Vec<UsedProduct>, Vec<LeftOutPart>),
        parts: Option<Vec<PartResource>>,
    ) -> Self {
        Self {
            pack: item.pack(),
            left_out: (item.kind == ItemKind::Package).then_some(left_out),
            low: on_hand.map(|units| item.is_low(units)),
            low_stock: item.low_stock,
            below_zero: on_hand.map(|units| units < 0),
            queue_id: item.queue(),
            id: item.id,
            kind: item.kind,
            price_minor: price.map(|price| price.price_minor),
            unit: item.unit,
            name: item.name,
            on_hand,
            icon: item.icon,
            colour: item.colour,
            asks_photo: item.asks_photo,
            asks_name: item.asks_name,
            tracked: item.tracked,
            offer,
            variant,
            uses,
            parts,
        }
    }
}

/// `GET /machine-states`: whether each active machine counts as running. The meters check the
/// attendants' own sales, so no other status and no cause is sent (AS8-11).
#[derive(Debug, Serialize)]
pub struct AppMachineStates {
    pub machines: Vec<AppMachineState>,
}

#[derive(Debug, Serialize)]
pub struct AppMachineState {
    pub id: Uuid,
    pub running: bool,
}

impl AppMachineStates {
    pub async fn load(
        shop: &Shop,
        live: &HashMap<Uuid, ChannelLive>,
        now_ms: i64,
    ) -> laravel::Result<Self> {
        let cycles = StoredCycles::of(shop.id).await?;
        let (fitted, _) = meter_states::fitted(shop, live, now_ms).await?;
        let running = |machine: &Machine, meter: &MeterState| {
            cycles.status(machine, None, meter, now_ms).code == StatusCode::Running
        };
        let machines = fitted
            .into_iter()
            .map(|(machine, on)| AppMachineState {
                id: machine.id,
                running: on.is_some_and(|on| running(&machine, &on.state)),
            })
            .collect();
        Ok(Self { machines })
    }
}
