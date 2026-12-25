//! `POST /shops/{shop}/sales`: the owner records a sale into the shop's open shift, or with no shift
//! when none is open (003 AS1-2 to AS1-4, AS1-8; 011 AS1-1 to AS1-5).

use laravel::http::UploadedFile;
use laravel::inertia;
use laravel::prelude::*;
use serde_json::json;

use crate::actions::Made;
use crate::actions::places::Place;
use crate::actions::sales;
use crate::actions::service_photos::{self, LightPhoto};
use crate::http::handlers::counters;
use crate::http::requests::sales::StoreSale;
use crate::models::{Order, SaleName, Shift, Shop, User};
use crate::services::Clock;
use crate::support::Money;

pub async fn store(
    Authenticated(user): Authenticated<User>,
    shop: Shop,
    clock: Inject<dyn Clock>,
    Valid(mut input): Valid<StoreSale>,
) -> laravel::Result<Redirect> {
    let place = Place::Shown {
        shop: shop.id,
        shift: input.shift_id,
    };
    let files = light(input.photos.take().unwrap_or_default()).await?;
    let new = input.sale(&files)?;
    let now_ms = clock.wall_ms();
    let sale = sales::record(&user, place, new, None, &Made::at(now_ms)).await?;
    service_photos::keep(&sale, files.into_iter().flatten().collect(), now_ms).await?;
    let total = Money(sale.total_minor).format(&shop.currency);
    let mut message = match sale.shift_id {
        Some(id) => {
            let attendant = Shift::find_or_fail(id).await?.attendant().await?;
            format!("Recorded {total} in {attendant}'s shift.")
        }
        None => format!("Recorded {total}. No shift open."),
    };
    let name = SaleName::find(sale.id).await?.map(|given| given.name);
    if let Some(order) = Order::of_sale(sale.id).await? {
        let shown = json!({ "id": order.id, "number": order.number, "name": name });
        inertia::flash("order", shown)?;
    } else if let Some(name) = name {
        message.push_str(&format!(" Name on the bag: {name}"));
    }
    inertia::flash("success", message)?;
    Ok(redirect!(counters::show, shop.id))
}

/// Each file as a light photo, checked again as one from a tablet (021 research R9).
async fn light(files: Vec<UploadedFile>) -> laravel::Result<Vec<Option<LightPhoto>>> {
    let mut light = Vec::with_capacity(files.len());
    for file in files {
        light.push(LightPhoto::read(file.bytes().await?.into()).await);
    }
    Ok(light)
}
