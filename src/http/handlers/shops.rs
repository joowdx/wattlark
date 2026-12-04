//! Adding a shop (005 AS1-3) and its settings (AS3-6). Refusals go back to the form beside the
//! field they name (`web_errors`).

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::shops::{self, NewShop, ShopChanges};
use crate::http::handlers::shop_statuses;
use crate::models::{Shop, User};
use crate::services::Clock;
use crate::services::recorder::Recorder;
use crate::support::shop_time;

const SETTINGS_OLD: [&str; 3] = ["name", "time_zone", "gap_threshold_s"];

#[laravel::input]
#[validate(authenticated)]
pub struct StoreShop {
    #[validate(required, max_length(100))]
    pub name: String,
    #[validate(required, timezone)]
    pub time_zone: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateShop {
    #[validate(required, max_length(100))]
    pub name: String,
    #[validate(required, timezone)]
    pub time_zone: String,
    #[validate(
        required,
        min_value(5).message("The gap threshold must be a whole number of seconds, 5–300."),
        max_value(300).message("The gap threshold must be a whole number of seconds, 5–300."),
        invalid = "The gap threshold must be a whole number of seconds, 5–300.",
    )]
    pub gap_threshold_s: i64,
}

pub async fn create() -> Page {
    inertia::render("Shops/Create", props! { time_zones => shop_time::zones() })
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    clock: Inject<dyn Clock>,
    Valid(input): Valid<StoreShop>,
) -> laravel::Result<Redirect> {
    let new = NewShop {
        name: input.name,
        time_zone: input.time_zone,
    };
    let shop = shops::create(user.id, new, clock.wall_ms()).await?;
    Ok(redirect!(shop_statuses::show, &shop))
}

/// The values come from the shared `currentShop`; `old` holds what a refused save sent.
pub async fn edit(_: Shop, request: Request) -> Page {
    let old: serde_json::Map<String, serde_json::Value> = SETTINGS_OLD
        .into_iter()
        .filter_map(|key| Some((key.to_owned(), request.old::<String>(key)?.into())))
        .collect();
    inertia::render(
        "Shops/Settings",
        props! { time_zones => shop_time::zones(), old },
    )
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    shop: Shop,
    recorder: Inject<Recorder>,
    Valid(input): Valid<UpdateShop>,
) -> laravel::Result<Redirect> {
    let changes = ShopChanges {
        name: Some(input.name),
        time_zone: Some(input.time_zone),
        gap_threshold_s: Some(input.gap_threshold_s),
    };
    let shop = shops::update(user.id, shop, changes, &recorder).await?;
    inertia::flash("success", "Settings saved.")?;
    Ok(redirect!(edit, &shop))
}
