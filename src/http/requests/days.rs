//! A range of the shop's local days typed as `YYYY-MM-DD` in a `GET` filter. Either end may be
//! blank; a refused date comes back as its reason by field so the page can show it beside the
//! typed value (005 AS4-3).

use std::collections::BTreeMap;

use laravel::validation::{Validate, ValidationError};

use crate::rules::{LocalDate, OnOrAfter};
use crate::support::shop_time;
use laravel::time::civil::Date;

pub type Refused = BTreeMap<String, String>;

#[derive(Validate)]
struct Days {
    #[validate(LocalDate.message("Enter a date as YYYY-MM-DD."))]
    from: String,
    #[validate(
        bail,
        LocalDate.message("Enter a date as YYYY-MM-DD."),
        OnOrAfter("from").message("The end date must be on or after the start date."),
    )]
    to: String,
}

/// The days from `from` to `to`, or each refused date's reason by field.
pub async fn local_days(
    from: &str,
    to: &str,
) -> laravel::Result<Result<(Option<Date>, Option<Date>), Refused>> {
    let days = Days {
        from: from.trim().to_owned(),
        to: to.trim().to_owned(),
    };
    match days.validate().await {
        Ok(()) => Ok(Ok((shop_time::date(&days.from), shop_time::date(&days.to)))),
        Err(ValidationError::Invalid(invalid)) => Ok(Err(invalid
            .errors()
            .iter()
            .filter_map(|(field, messages)| Some((field.clone(), messages.first()?.clone())))
            .collect())),
        Err(ValidationError::Failed(e)) => Err(e),
    }
}
