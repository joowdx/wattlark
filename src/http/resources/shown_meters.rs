//! What a meter is called and what it can do, told by its driver: no page knows a maker.

use serde::Serialize;

use crate::models::Meter;
use crate::services::Drivers;
use crate::services::meter_driver::{MeterKind, MeterModel, SignIn};

#[derive(Debug, Clone, Serialize)]
pub struct ShownMeter {
    pub maker: &'static str,
    pub model: String,
    pub kind: &'static str,
}

impl ShownMeter {
    /// A model this program no longer knows is shown by its code.
    pub fn of(meter: &Meter, drivers: &Drivers) -> Self {
        let model = drivers.model(&meter.driver, &meter.model);
        Self {
            maker: drivers.meters(&meter.driver).map_or("", |d| d.maker()),
            model: model.map_or_else(|| meter.model.clone(), |m| m.name.to_owned()),
            kind: model.map_or(MeterKind::Plug, |m| m.kind).as_str(),
        }
    }
}

/// How the meter signs in: its model's way, or by what is stored of a model no longer known.
pub fn sign_in(meter: &Meter, model: Option<&MeterModel>) -> SignIn {
    match model {
        Some(model) => model.sign_in,
        None if meter.account_id.is_some() => SignIn::Account,
        None if meter.password_ct.is_some() => SignIn::OwnPassword,
        None => SignIn::Nothing,
    }
}

/// A meter the program can read, for the list on the Meters page.
#[derive(Debug, Serialize)]
pub struct SupportedMeter {
    pub maker: &'static str,
    pub model: &'static str,
    /// Tried with a real one.
    pub tried: bool,
}

impl SupportedMeter {
    pub fn all(drivers: &Drivers) -> Vec<Self> {
        let supported = drivers.supported();
        supported
            .map(|(driver, model)| Self {
                maker: driver.maker(),
                model: model.name,
                tried: model.tried,
            })
            .collect()
    }
}
