//! What the owner wants to see on the page Payments (026 contracts/owner-web.md "The page's address").

use std::str::FromStr;

use laravel::str::Uuid;
use laravel::time::ToSpan;
use laravel::time::civil::Date;

use crate::http::requests::days::{Refused, local_days};
use crate::models::{Shift, Shop};
use crate::services::payment_list::{Of, PaidBy, Show};
use crate::services::payment_search::Number;
use crate::services::sales_periods::Within;
use crate::support::shop_time;

/// The days shown when none is picked, today included.
const DAYS: i64 = 7;

const SHORT: &str = "Type at least 4 characters.";

/// Longer than any receipt's number; a much longer one fails in the database.
const LONGEST: usize = 100;
const LONG: &str = "Type at most 100 characters.";

#[laravel::query]
#[derive(serde::Serialize)]
pub struct PaymentsFilter {
    /// Days of the payment, or with `of=shifts` those on which its shift was opened.
    pub from: Option<String>,
    pub to: Option<String>,
    /// A method's id, or `cash`.
    pub method: Option<String>,
    /// `look` or `open`.
    pub show: Option<String>,
    /// A number to search for. The days, the method and `show` stay in the address and are not used.
    pub number: Option<String>,
    pub shift: Option<String>,
    /// What was taken with no shift, and with `owner` by whom.
    pub day: Option<String>,
    pub owner: Option<String>,
    pub of: Option<String>,
    /// With `of=shifts`: whose.
    pub attendant: Option<String>,
}

impl PaymentsFilter {
    /// None when it names nothing of `shop`; what was refused comes with its reason.
    pub async fn of(
        &self,
        shop: &Shop,
        today: Date,
    ) -> laravel::Result<Option<Result<Of, Refused>>> {
        if let Some(number) = given(&self.number) {
            let refused = |why: &str| Err(Refused::from([("number".to_owned(), why.to_owned())]));
            return Ok(Some(match Number::parse(number) {
                _ if number.len() > LONGEST => refused(LONG),
                Some(number) => Ok(Of::Number(number)),
                None => refused(SHORT),
            }));
        }
        if let Some(shift) = given(&self.shift) {
            let Ok(id) = shift.parse::<Uuid>() else {
                return Ok(None);
            };
            let shift = Shift::find(id).await?.filter(|s| s.shop_id == shop.id);
            return Ok(shift.map(|s| Ok(Of::Figure(Within::Shift(Box::new(s))))));
        }
        let (Ok(owner), Ok(attendant)) = (id(&self.owner), id(&self.attendant)) else {
            return Ok(None);
        };
        if let Some(day) = given(&self.day) {
            let day = shop_time::date(day);
            return Ok(day.map(|day| Ok(Of::Figure(Within::Day { day, owner }))));
        }
        let (from, to) = (given(&self.from), given(&self.to));
        let days = local_days(from.unwrap_or_default(), to.unwrap_or_default()).await?;
        Ok(Some(days.map(|days| match (self.of.as_deref(), days) {
            (Some("shifts"), days) => Of::Figure(Within::Period { days, attendant }),
            (_, (None, None)) => Of::Days((Some(today.saturating_sub((DAYS - 1).days())), None)),
            (_, days) => Of::Days(days),
        })))
    }

    /// None for any; an error when it is no method's id.
    pub fn paid_by(&self) -> Result<Option<PaidBy>, <Uuid as FromStr>::Err> {
        match given(&self.method) {
            None => Ok(None),
            Some("cash") => Ok(Some(PaidBy::Cash)),
            Some(method) => method.parse().map(|id| Some(PaidBy::Method(id))),
        }
    }

    pub fn show(&self) -> Show {
        match self.show.as_deref() {
            Some("look") => Show::Look,
            Some("open") => Show::Open,
            _ => Show::All,
        }
    }
}

fn given(typed: &Option<String>) -> Option<&str> {
    typed.as_deref().map(str::trim).filter(|t| !t.is_empty())
}

/// The id typed, if any; an error when it is none.
fn id(typed: &Option<String>) -> Result<Option<Uuid>, <Uuid as FromStr>::Err> {
    given(typed).map(str::parse).transpose()
}
