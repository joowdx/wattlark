//! Changing the photos of an order until the work on them starts (021 FR-016, FR-029, R22 to R24): a
//! photo is added, replaced or removed. The sale and every photo it ever had stay.

use laravel::db;
use laravel::model::create;
use laravel::prelude::*;
use laravel::str::Uuid;

use super::sale_photos::{MOST, single_name};
use super::{Made, Refusal};
use crate::models::{
    Asks, AuditAction, AuditEntity, AuditEntry, NewAuditEntry, Order, PhotoChange, ServicePhoto,
    ServicePhotoChange, SoldItem, User,
};
use crate::services::order_states::{self, OrderState};
use crate::services::{queue_news, sales_ledger};
use crate::support::{on_heap, transaction};

/// The code of a change that came after the work had started.
pub const LOCKED: &str = "photos_locked";

/// One change of one photo: `adds` alone, `removes` alone, or both to replace one.
#[derive(Clone)]
pub struct NewPhotoChange {
    pub submit_key: String,
    /// The place in the sale, from 1.
    pub line: i64,
    /// The place in the package of the line, from 1; None outside a package.
    pub part: Option<i64>,
    /// The single item, from 1.
    pub piece: i64,
    /// The fingerprint of the photo that goes.
    pub removes: Option<String>,
    pub adds: Option<AddedPhoto>,
}

#[derive(Clone)]
pub struct AddedPhoto {
    pub sha256: String,
    /// How long before the change it was taken.
    pub before_ms: i64,
}

impl NewPhotoChange {
    /// None when it neither removes nor adds a photo.
    pub fn change(&self) -> Option<PhotoChange> {
        match (&self.removes, &self.adds) {
            (None, Some(_)) => Some(PhotoChange::Added),
            (Some(_), Some(_)) => Some(PhotoChange::Replaced),
            (Some(_), None) => Some(PhotoChange::Removed),
            (None, None) => None,
        }
    }

    pub fn is_of(&self, item: &SoldItem) -> bool {
        item.taken_with.is_none()
            && item.line_no == self.line
            && item.part_no == self.part
            && (1..=item.quantity).contains(&self.piece)
    }
}

/// What a change does once every rule let it through.
struct Allowed {
    change: PhotoChange,
    removed: Option<ServicePhoto>,
    /// The place of the new photo among those of its single item.
    position: i64,
}

/// Stores the change once per `submit_key`. `phone` is the tablet it came from; None on the web.
pub async fn change(
    actor: &User,
    order: &Order,
    new: NewPhotoChange,
    phone: Option<Uuid>,
    made: &Made,
) -> laravel::Result<ServicePhotoChange> {
    if let Some(change) = ServicePhotoChange::known(order.shop_id, &new.submit_key).await? {
        return Ok(change);
    }
    let changed = transaction::write(async || {
        let change = on_heap(|| store(actor, order, &new, phone, made)).await?;
        queue_news::after_save(order).await?;
        Ok(change)
    })
    .await;
    match changed {
        // The same key won a race with this request: answer with the stored change.
        Err(error) if db::is_unique_violation(&error) => {
            let known = ServicePhotoChange::known(order.shop_id, &new.submit_key).await?;
            known.ok_or(error)
        }
        other => other,
    }
}

async fn store(
    actor: &User,
    order: &Order,
    new: &NewPhotoChange,
    phone: Option<Uuid>,
    made: &Made,
) -> laravel::Result<ServicePhotoChange> {
    let (item, allowed) = judge(order, new, made).await?;
    let change = create!(ServicePhotoChange {
        shop_id: order.shop_id,
        order_id: order.id,
        sale_id: order.sale_id,
        sale_line_id: item.line_id,
        sale_part_id: item.part_id,
        piece: new.piece,
        change: allowed.change,
        removed_photo_id: allowed.removed.as_ref().map(|photo| photo.id),
        user_id: actor.id,
        phone_id: phone,
        ts_ms: made.ms,
        arrived_ms: made.arrived_ms,
        time_certain: made.certain,
        submit_key: new.submit_key.clone(),
    })
    .await?;
    let added = match &new.adds {
        Some(photo) => Some(add(&change, photo, allowed.position).await?),
        None => None,
    };
    let mut data =
        sales_ledger::photo_change_data(&change, allowed.removed.as_ref(), added.as_ref());
    made.stamp(&mut data);
    AuditEntry::append(NewAuditEntry {
        actor: Some(made.actor(actor.id)),
        shop: Some(order.shop_id),
        entity: AuditEntity::ServicePhoto,
        entity_id: change.id,
        action: AuditAction::Record,
        data,
    })
    .await?;
    Ok(change)
}

/// The rule that refuses `new` as things are now; None when it can be stored. One that is stored
/// already is only told when the work had started before it.
pub async fn refused_for(
    order: &Order,
    new: &NewPhotoChange,
    made: &Made,
) -> laravel::Result<Option<&'static str>> {
    let code = match judge(order, new, made).await {
        Ok(_) => return Ok(None),
        Err(error) => match error.downcast_ref::<Refusal>() {
            Some(refusal) => refusal.code,
            None => return Err(error),
        },
    };
    let stored = ServicePhotoChange::known(order.shop_id, &new.submit_key).await?;
    Ok((stored.is_none() || code == LOCKED).then_some(code))
}

async fn judge(
    order: &Order,
    new: &NewPhotoChange,
    made: &Made,
) -> laravel::Result<(SoldItem, Allowed)> {
    let state = order_states::of(vec![order.clone()]).await?.pop();
    let state = state.or_abort(404)?;
    let (item, asks) = item_of(&state, new)?;
    refuse_if_locked(&state, item, made)?;
    let photos = ServicePhoto::standing_of([order.sale_id]).await?;
    let of_piece = |photo: &ServicePhoto| {
        photo.sale_line_id == item.line_id
            && photo.sale_part_id == item.part_id
            && photo.piece == new.piece
    };
    let photos = photos.into_iter().filter(of_piece).collect();
    let name = single_name(&state.bought, item, new.piece);
    let allowed = allowed(asks, &name, photos, new)?;
    Ok((item.clone(), allowed))
}

async fn add(
    change: &ServicePhotoChange,
    photo: &AddedPhoto,
    position: i64,
) -> laravel::Result<ServicePhoto> {
    create!(ServicePhoto {
        shop_id: change.shop_id,
        sale_id: change.sale_id,
        sale_line_id: change.sale_line_id,
        sale_part_id: change.sale_part_id,
        piece: change.piece,
        position: position,
        sha256: photo.sha256.clone(),
        taken_ms: change.ts_ms - photo.before_ms,
        change_id: Some(change.id),
    })
    .await
}

/// The item that `new` names, and what its single item asked for as it was sold.
fn item_of<'a>(
    state: &'a OrderState,
    new: &NewPhotoChange,
) -> laravel::Result<(&'a SoldItem, Asks)> {
    let item = state.bought.iter().find(|item| new.is_of(item));
    let item = item.ok_or_else(|| Refusal::invalid("piece", "This is not in the order."))?;
    let asks = item.photo_asked(&state.bought, new.piece);
    if asks == Asks::No {
        let name = single_name(&state.bought, item, new.piece);
        let message = format!("{name} does not ask for a photo.");
        return Err(Refusal::invalid("piece", message));
    }
    Ok((item, asks))
}

/// One made without the server is judged by the steps known of its own time. The owner who accepts one
/// decides now.
fn refuse_if_locked(state: &OrderState, item: &SoldItem, made: &Made) -> laravel::Result<()> {
    let of_then = made.waited() && made.accepted().is_none();
    let voided = match state.voided_ms {
        Some(ms) => !of_then || ms <= made.ms,
        None => false,
    };
    let open = match of_then {
        true => state
            .as_of(made.ms, &[])
            .takes_photos_of(item, &state.bought),
        false => state.now.takes_photos_of(item, &state.bought),
    };
    if voided || !open {
        return Err(Refusal::conflict(
            LOCKED,
            "_form",
            "The photos can no longer be changed. The work has started.",
        ));
    }
    Ok(())
}

/// Whether `new` can be done to the `photos` that stand of its single item, called `name`, which `asks`
/// for them, whenever it was made.
fn allowed(
    asks: Asks,
    name: &str,
    photos: Vec<ServicePhoto>,
    new: &NewPhotoChange,
) -> laravel::Result<Allowed> {
    let change = new.change();
    let change = change.ok_or_else(|| Refusal::invalid("adds", "Add or remove a photo."))?;
    let removed = match &new.removes {
        None => None,
        Some(sha256) => {
            let photo = photos.iter().find(|photo| photo.sha256 == *sha256);
            let changed = "This photo was already changed.";
            let photo =
                photo.ok_or_else(|| Refusal::conflict("photo_changed", "_form", changed))?;
            Some(photo.clone())
        }
    };
    if let Some(added) = &new.adds
        && photos.iter().any(|photo| photo.sha256 == added.sha256)
    {
        let message = format!("{name} already has this photo.");
        return Err(Refusal::invalid("adds", message));
    }
    if change == PhotoChange::Added && photos.len() >= MOST {
        let message = format!("This item already has {MOST} photos.");
        return Err(Refusal::conflict("photos_full", "_form", message));
    }
    let last = photos.len() == 1 && asks == Asks::Required;
    if change == PhotoChange::Removed && last {
        return Err(Refusal::lacking(
            "photo_needed",
            "removes",
            "This item needs a photo. Replace this one instead.",
        ));
    }
    let free = |position: &i64| photos.iter().all(|photo| photo.position != *position);
    let position = match &removed {
        Some(photo) => photo.position,
        None => (1..).find(free).unwrap_or(1),
    };
    Ok(Allowed {
        change,
        removed,
        position,
    })
}
