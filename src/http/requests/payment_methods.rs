//! Payment methods (015 US6): a name of 1–40 characters (data-model.md
//! payment_method_versions.name), whether a sale asks for a reference number, and either the number
//! of an account or its payment code with the account's full name of at most 60 characters.

use std::str::FromStr;

use laravel::str::Uuid;
use laravel::validation::Sometimes;

use crate::actions::payment_codes::NewCode;
use crate::actions::payment_methods::{MethodChanges, NewMethod};
use crate::http::requests::days::local_days;
use crate::models::{Shift, Shop};
use crate::services::sales_periods::Within;
use crate::support::shop_time;

#[laravel::input]
#[validate(authenticated)]
pub struct StorePaymentMethod {
    #[validate(required, max_length(40))]
    pub name: String,
    pub asks_reference: bool,
    #[validate(required_without(content))]
    pub number: Option<String>,
    pub content: Option<String>,
    #[validate(max_length(60))]
    pub full_name: Option<String>,
}

impl From<StorePaymentMethod> for NewMethod {
    fn from(input: StorePaymentMethod) -> Self {
        Self {
            name: input.name,
            asks_reference: input.asks_reference,
            number: input.number,
            code: input
                .content
                .map(|content| NewCode::new(content, input.full_name.as_deref())),
        }
    }
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePaymentMethod {
    #[validate(required, max_length(40))]
    pub name: Sometimes<String>,
    pub active: Sometimes<bool>,
    pub asks_reference: Sometimes<bool>,
    #[validate(required)]
    pub number: Sometimes<String>,
    #[validate(max_length(60))]
    pub full_name: Sometimes<Option<String>>,
}

impl UpdatePaymentMethod {
    pub fn changes(&self) -> MethodChanges {
        MethodChanges {
            name: self.name.present().cloned(),
            active: self.active.present().copied(),
            asks_reference: self.asks_reference.present().copied(),
            number: self.number.present().cloned(),
            full_name: self
                .full_name
                .present()
                .map(|name| name.clone().unwrap_or_default()),
        }
    }
}

/// Which of a method's sales the owner asked for: a shift's, a day's with no shift, or a period's.
#[laravel::query]
#[derive(serde::Serialize)]
pub struct MethodSalesFilter {
    pub shift: Option<String>,
    pub day: Option<String>,
    /// With `day`: whose.
    pub owner: Option<String>,
    pub from: Option<String>,
    pub to: Option<String>,
    /// With a period: whose shifts.
    pub attendant: Option<String>,
}

impl MethodSalesFilter {
    /// None when it names nothing of `shop`, or no day.
    pub async fn within(&self, shop: &Shop) -> laravel::Result<Option<Within>> {
        if let Some(shift) = &self.shift {
            let Ok(id) = shift.parse::<Uuid>() else {
                return Ok(None);
            };
            let shift = Shift::find(id).await?.filter(|s| s.shop_id == shop.id);
            return Ok(shift.map(|s| Within::Shift(Box::new(s))));
        }
        let (Ok(owner), Ok(attendant)) = (id(&self.owner), id(&self.attendant)) else {
            return Ok(None);
        };
        if let Some(day) = &self.day {
            return Ok(shop_time::date(day).map(|day| Within::Day { day, owner }));
        }
        let blank = String::new();
        let from = self.from.as_ref().unwrap_or(&blank);
        let to = self.to.as_ref().unwrap_or(&blank);
        let days = local_days(from, to).await?.ok();
        Ok(days.map(|days| Within::Period { days, attendant }))
    }
}

/// The id typed, if any; an error when it is none.
fn id(typed: &Option<String>) -> Result<Option<Uuid>, <Uuid as FromStr>::Err> {
    typed.as_deref().map(str::parse).transpose()
}
