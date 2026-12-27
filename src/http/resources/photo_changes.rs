//! The photos of a sale that changed after it, for the owner (021 AS5-5).

use std::collections::{HashMap, HashSet};

use laravel::str::Uuid;
use serde::Serialize;

use super::{ServicePhotoResource, held_orders};
use crate::actions::is_late;
use crate::actions::phone_records::Work;
use crate::actions::sale_photos::single_name;
use crate::http::requests::records::read_back;
use crate::models::{
    AuditEntry, Order, Phone, PhotoChange, RecordKind, Sale, ServicePhoto, ServicePhotoChange,
    SoldItem, User,
};
use crate::services::held_records;
use crate::services::order_states::{self, OrderState};
use crate::services::service_photos;

#[derive(Clone, Debug, Serialize)]
pub struct PhotoChangeResource {
    pub id: Uuid,
    pub change: PhotoChange,
    /// The single item, by its number where the order has more than one.
    pub item: String,
    /// The one that went, or the one that was added.
    pub photo: ServicePhotoResource,
    pub by: String,
    /// The tablet it came from; none when made on the web.
    pub phone: Option<String>,
    pub ts_ms: i64,
    pub arrived_ms: i64,
    /// It reached the server more than a minute after it was made.
    pub late: bool,
    pub time_certain: bool,
    /// By the steps known now, the work had started when it was made.
    pub after_start: bool,
}

impl PhotoChangeResource {
    /// Those of each of `sales`, the last one first, with a fixed number of queries.
    pub(super) async fn of_sales(sales: &[Sale]) -> laravel::Result<HashMap<Uuid, Vec<Self>>> {
        let ids: Vec<Uuid> = sales.iter().map(|sale| sale.id).collect();
        let changes = ServicePhotoChange::query()
            .filter(ServicePhotoChange::sale_id.is_in(ids.iter().copied()))
            .order_by(ServicePhotoChange::ts_ms.desc())
            .order_by(ServicePhotoChange::arrived_ms.desc())
            .order_by(ServicePhotoChange::id.desc())
            .get()
            .await?;
        if changes.is_empty() {
            return Ok(HashMap::new());
        }
        let orders = Order::query().filter(Order::id.is_in(changes.iter().map(|c| c.order_id)));
        let states = order_states::of(orders.get().await?).await?;
        let states: HashMap<Uuid, OrderState> =
            states.into_iter().map(|s| (s.order.id, s)).collect();
        let photos = ServicePhoto::of_sales(ids).await?;
        let brought = photos.iter().filter_map(|p| Some((p.change_id?, p.id)));
        let brought: HashMap<Uuid, Uuid> = brought.collect();
        let photos = service_photos::with_states(photos, sales).await?;
        let photos: HashMap<Uuid, ServicePhotoResource> =
            photos.into_iter().map(|p| (p.photo.id, p.into())).collect();
        let people = User::names(changes.iter().map(|c| c.user_id)).await?;
        let phones = Phone::names(changes.iter().filter_map(|c| c.phone_id)).await?;

        let row = |change: &ServicePhotoChange| {
            let state = states.get(&change.order_id)?;
            let item = item_of(&state.bought, change)?;
            let photo = change
                .removed_photo_id
                .or_else(|| brought.get(&change.id).copied())?;
            Some(Self {
                id: change.id,
                change: change.change,
                item: single_name(&state.bought, item, change.piece),
                photo: photos.get(&photo)?.clone(),
                by: people.get(&change.user_id).cloned().unwrap_or_default(),
                phone: change.phone_id.and_then(|id| phones.get(&id).cloned()),
                ts_ms: change.ts_ms,
                arrived_ms: change.arrived_ms,
                late: is_late(change.ts_ms, change.arrived_ms),
                time_certain: change.time_certain,
                after_start: !state
                    .as_of(change.ts_ms, &[])
                    .takes_photos_of(item, &state.bought),
            })
        };
        let mut of_sale: HashMap<Uuid, Vec<Self>> = HashMap::new();
        for change in &changes {
            of_sale
                .entry(change.sale_id)
                .or_default()
                .extend(row(change));
        }
        Ok(of_sale)
    }
}

fn item_of<'a>(bought: &'a [SoldItem], change: &ServicePhotoChange) -> Option<&'a SoldItem> {
    let sold = (change.sale_line_id, change.sale_part_id);
    bought.iter().find(|i| (i.line_id, i.part_id) == sold)
}

/// The items, by order and place, with a change that waits for the owner.
pub(super) struct WaitingChanges(HashSet<(Uuid, i64, Option<i64>)>);

impl WaitingChanges {
    pub(super) async fn of(shop: Uuid) -> laravel::Result<Self> {
        let mut items = HashSet::new();
        for record in held_records::undecided(shop).await? {
            if record.kind != Some(RecordKind::Photos) {
                continue;
            }
            let Some(Work::Photos { order, change }) = read_back(&record.payload).await? else {
                continue;
            };
            if let Some(order) = held_orders::find(&record, &order).await? {
                items.insert((order.id, change.line, change.part));
            }
        }
        Ok(Self(items))
    }

    pub(super) fn of_item(&self, order: Uuid, item: &SoldItem) -> bool {
        self.0.contains(&(order, item.line_no, item.part_no))
    }
}

/// What the changes of photos among `entries` did, by the id of the change, in the words of the change
/// history.
pub(super) async fn in_words(entries: &[AuditEntry]) -> laravel::Result<HashMap<Uuid, String>> {
    let of_photos = |e: &&AuditEntry| e.entity == "service_photo";
    let ids: Vec<Uuid> = entries
        .iter()
        .filter(of_photos)
        .map(|e| e.entity_id)
        .collect();
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    let changes = ServicePhotoChange::query().filter(ServicePhotoChange::id.is_in(ids));
    let changes = changes.get().await?;
    let bought = SoldItem::of_sales(changes.iter().map(|c| c.sale_id)).await?;
    let orders = Order::query().filter(Order::id.is_in(changes.iter().map(|c| c.order_id)));
    let orders = orders.get().await?.into_iter().map(|o| (o.id, o.number));
    let numbers: HashMap<Uuid, i64> = orders.collect();
    let phones = Phone::names(changes.iter().filter_map(|c| c.phone_id)).await?;
    let words = |change: &ServicePhotoChange| {
        let bought = bought.get(&change.sale_id)?;
        let item = single_name(bought, item_of(bought, change)?, change.piece);
        let of = format!("{item} of order {}", numbers.get(&change.order_id)?);
        let did = match change.change {
            PhotoChange::Added => format!("Photo added to {of}"),
            PhotoChange::Replaced => format!("Photo of {of} replaced"),
            PhotoChange::Removed => format!("Photo removed from {of}"),
        };
        let device = change.phone_id.and_then(|id| phones.get(&id));
        let device = device.map_or_else(String::new, |device| format!(" — device: {device}"));
        Some((change.id, did + &device))
    };
    Ok(changes.iter().filter_map(words).collect())
}
