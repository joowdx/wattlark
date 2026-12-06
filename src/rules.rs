//! Validation rules the built-in ones do not cover.

use laravel::validation::{Field, InputValue, RuleError, ValidationRule};

use crate::support::{Money, shop_time};

/// The end of a span at most `max` past the start in field `from`.
pub struct SpanAtMost {
    from: &'static str,
    max: i64,
}

impl SpanAtMost {
    pub const fn after(from: &'static str, max: i64) -> Self {
        Self { from, max }
    }
}

impl ValidationRule for SpanAtMost {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let end = field.value.and_then(whole);
        let start = field.get(self.from).and_then(whole);
        match (end, start) {
            (Some(end), Some(start)) if end.saturating_sub(start) > self.max => {
                Err(field.reject("The :attribute span is too long."))
            }
            _ => Ok(()),
        }
    }
}

fn whole(value: &InputValue) -> Option<i64> {
    match value.as_number() {
        Some(n) => n.as_i64(),
        None => value.as_str()?.parse().ok(),
    }
}

/// A calendar date typed as `YYYY-MM-DD`.
pub struct LocalDate;

impl ValidationRule for LocalDate {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match field.value.and_then(InputValue::as_str) {
            Some(text) if shop_time::date(text).is_none() => {
                Err(field.reject("The :attribute field must be a date."))
            }
            _ => Ok(()),
        }
    }
}

/// A `YYYY-MM-DD` date on or after the one in field `from`; skipped unless both are dates.
pub struct OnOrAfter(pub &'static str);

impl ValidationRule for OnOrAfter {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let day = |v: Option<&InputValue>| shop_time::date(v?.as_str()?);
        match (day(field.value), day(field.get(self.0))) {
            (Some(end), Some(start)) if end < start => {
                Err(field.reject("The :attribute is before the start date."))
            }
            _ => Ok(()),
        }
    }
}

/// Text of `value`, unless it is missing or blank.
fn given(value: Option<&InputValue>) -> Option<&str> {
    value?.as_str().filter(|t| !t.trim().is_empty())
}

/// A local date-time in the zone named by field `zone`, as ms (008 R1).
fn local(field: &Field<'_>, value: Option<&InputValue>) -> Option<i64> {
    shop_time::local_ms(given(value)?, field.get("zone")?.as_str()?)
}

/// A local date-time typed as `YYYY-MM-DDTHH:MM[:SS]`; blank passes.
pub struct LocalDateTime;

impl ValidationRule for LocalDateTime {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match given(field.value) {
            Some(_) if local(field, field.value).is_none() => {
                Err(field.reject("The :attribute field must be a date and time."))
            }
            _ => Ok(()),
        }
    }
}

/// Given exactly when field `.0` is.
pub struct Paired(pub &'static str);

impl ValidationRule for Paired {
    fn implicit(&self) -> bool {
        true
    }

    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match given(field.value).is_some() == given(field.get(self.0)).is_some() {
            true => Ok(()),
            false => Err(field.reject("The :attribute field needs its pair.")),
        }
    }
}

/// Given only when field `.0` is blank.
pub struct Alone(pub &'static str);

impl ValidationRule for Alone {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match given(field.value).is_some() && given(field.get(self.0)).is_some() {
            true => Err(field.reject("The :attribute field cannot be given with another.")),
            false => Ok(()),
        }
    }
}

/// A local date-time whose distance after the one in field `from` is within `min..=max` ms;
/// skipped unless both are date-times. `min` 1 is "strictly after".
pub struct LocalSpan {
    from: &'static str,
    min: i64,
    max: i64,
}

impl LocalSpan {
    pub const fn after(from: &'static str) -> Self {
        Self::within(from, 1, i64::MAX)
    }

    pub const fn within(from: &'static str, min: i64, max: i64) -> Self {
        Self { from, min, max }
    }
}

impl ValidationRule for LocalSpan {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match (
            local(field, field.value),
            local(field, field.get(self.from)),
        ) {
            (Some(end), Some(start)) if !(self.min..=self.max).contains(&(end - start)) => {
                Err(field.reject("The :attribute span is out of range."))
            }
            _ => Ok(()),
        }
    }
}

/// A local date-time no more than `grace_ms` after the epoch ms in field `now`.
pub struct NotAfterNow {
    now: &'static str,
    grace_ms: i64,
}

impl NotAfterNow {
    pub const fn in_field(now: &'static str, grace_ms: i64) -> Self {
        Self { now, grace_ms }
    }
}

impl ValidationRule for NotAfterNow {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match (
            local(field, field.value),
            field.get(self.now).and_then(whole),
        ) {
            (Some(end), Some(now)) if end > now + self.grace_ms => {
                Err(field.reject("The :attribute is in the future."))
            }
            _ => Ok(()),
        }
    }
}

/// A whole number from `.0` to `.1`; blank passes.
pub struct WholeBetween(pub i64, pub i64);

impl ValidationRule for WholeBetween {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some(text) = given(field.value) else {
            return Ok(());
        };
        match text.trim().parse::<i64>() {
            Ok(n) if (self.0..=self.1).contains(&n) => Ok(()),
            _ => Err(field.reject("The :attribute field is out of range.")),
        }
    }
}

/// An amount typed like `1240.50` (003 research R3); `positive` also refuses zero. Blank passes.
pub struct Amount {
    positive: bool,
}

impl Amount {
    pub const fn any() -> Self {
        Self { positive: false }
    }

    pub const fn positive() -> Self {
        Self { positive: true }
    }
}

impl ValidationRule for Amount {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some(text) = given(field.value) else {
            return Ok(());
        };
        match Money::parse(text) {
            None => Err(field.reject("Type the amount like 1240.50, without commas")),
            Some(Money(0)) if self.positive => {
                Err(field.reject("The :attribute must be more than zero."))
            }
            Some(_) => Ok(()),
        }
    }
}
