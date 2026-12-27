//! Queues in Setup (028 US1): list, add, change as a whole and take out of use.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::queues;
use crate::http::requests::queues::{StoreQueue, UpdateQueue};
use crate::http::resources::SetupQueue;
use crate::models::{Queue, Shop, User};

pub async fn index(_: Authenticated<User>, shop: Shop) -> laravel::Result<Page> {
    // Read first: what is changed meanwhile is refused then.
    let revision = Shop::setup_revision(shop.id).await?;
    let queues = SetupQueue::of_shop(shop.id).await?;
    Ok(inertia::render("Queues", props! { queues, revision }))
}

pub async fn store(
    Authenticated(owner): Authenticated<User>,
    shop: Shop,
    Valid(input): Valid<StoreQueue>,
) -> laravel::Result<Redirect> {
    let queue = queues::add(owner.id, &shop, &input.form()).await?;
    inertia::flash("success", format!("{} added.", queue.name))?;
    Ok(redirect!(index, shop.id))
}

pub async fn update(
    Authenticated(owner): Authenticated<User>,
    queue: Queue,
    Valid(input): Valid<UpdateQueue>,
) -> laravel::Result<Redirect> {
    let (form, gone, revision) = input.parts();
    queues::change(owner.id, &queue, &form, &gone, revision).await?;
    inertia::flash("success", "Queue saved.")?;
    Ok(redirect!(index, queue.shop_id))
}

pub async fn destroy(
    Authenticated(owner): Authenticated<User>,
    queue: Queue,
) -> laravel::Result<Redirect> {
    queues::remove(owner.id, &queue).await?;
    inertia::flash("success", format!("{} removed.", queue.name))?;
    Ok(redirect!(index, queue.shop_id))
}
