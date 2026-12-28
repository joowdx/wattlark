//! The other networks that a scan searches, from Add meter (022 FR-030).

use laravel::prelude::*;

use super::meters;
use crate::actions::meter_networks;
use crate::http::requests::meters::UpdateMeterNetworks;
use crate::models::{Shop, User};

pub async fn update(
    Authenticated(owner): Authenticated<User>,
    shop: Shop,
    Valid(input): Valid<UpdateMeterNetworks>,
) -> laravel::Result<Redirect> {
    meter_networks::save(owner.id, &shop, &input.networks).await?;
    Ok(redirect!(meters::index, &shop))
}
