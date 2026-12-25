//! Adding a shop (005 AS1-3) and its settings (AS3-6). Refusals go back to the form beside the
//! field they name (`web_errors`).

use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::Sometimes;
use serde_json::json;

use crate::actions::shop_icons::{IconChange, NewPicture, PictureChange};
use crate::actions::shops::{self, ShopChanges};
use crate::http::handlers::shop_statuses;
use crate::http::requests::shops::StoreShop;
use crate::models::{IconBackground, Shop, User};
use crate::services::Clock;
use crate::services::recorder::Recorder;
use crate::support::shop_picture::{self, PictureRefusal};
use crate::support::shop_time;

const SETTINGS_OLD: [&str; 4] = ["name", "time_zone", "gap_threshold_s", "currency"];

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
    #[validate(regex(r"\A[A-Z]{3}\z").message("Use a three-letter currency code, like PHP."))]
    pub currency: Sometimes<String>,
    pub icon: Option<UploadedFile>,
    pub icon_removed: Option<bool>,
    pub icon_background: Option<IconBackground>,
}

impl UpdateShop {
    /// What the save does to the icon; a file wins over a removal (020 contracts/routes.md).
    async fn icon_change(&self, now_ms: i64) -> laravel::Result<IconChange> {
        let picture = match &self.icon {
            Some(file) => PictureChange::Set(NewPicture::make(file.bytes().await?, now_ms).await?),
            None if self.icon_removed == Some(true) => PictureChange::Remove,
            None => PictureChange::Keep,
        };
        Ok(IconChange {
            picture,
            background: self.icon_background,
        })
    }
}

pub async fn create() -> Page {
    inertia::render("Shops/Create", props! { time_zones => shop_time::zones() })
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    clock: Inject<dyn Clock>,
    Valid(input): Valid<StoreShop>,
) -> laravel::Result<Redirect> {
    let shop = shops::create(user.id, input.into(), clock.wall_ms()).await?;
    Ok(redirect!(shop_statuses::show, &shop))
}

/// The values come from the shared `currentShop`; `old` holds what a refused save sent.
pub async fn edit(shop: Shop, request: Request) -> laravel::Result<Page> {
    let currency_locked = shops::currency_locked(shop.id).await?;
    let old: serde_json::Map<String, serde_json::Value> = SETTINGS_OLD
        .into_iter()
        .filter_map(|key| Some((key.to_owned(), request.old::<String>(key)?.into())))
        .collect();
    Ok(inertia::render(
        "Shops/Settings",
        props! {
            time_zones => shop_time::zones(),
            old,
            currency_locked,
            icon_limit => json!({
                "bytes": shop_picture::MAX_BYTES,
                "message": PictureRefusal::TooHeavy.to_string(),
            }),
        },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    shop: Shop,
    recorder: Inject<Recorder>,
    clock: Inject<dyn Clock>,
    Valid(input): Valid<UpdateShop>,
) -> laravel::Result<Redirect> {
    let icon = input.icon_change(clock.wall_ms()).await?;
    let changes = ShopChanges {
        name: Some(input.name),
        time_zone: Some(input.time_zone),
        gap_threshold_s: Some(input.gap_threshold_s),
        currency: input.currency.present().cloned(),
        icon,
    };
    let shop = shops::update(user.id, shop, changes, &recorder).await?;
    inertia::flash("success", "Settings saved.")?;
    Ok(redirect!(edit, &shop))
}
