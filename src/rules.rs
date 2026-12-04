//! Validation rules the built-in ones do not cover.

use laravel::validation::{Field, InputValue, RuleError, ValidationRule};

use crate::support::shop_time;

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
