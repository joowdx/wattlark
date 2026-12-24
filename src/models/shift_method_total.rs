use std::collections::HashMap;

use laravel::model::model;
use laravel::str::Uuid;

use crate::models::Shift;

/// What one payment method had taken when a shift closed, under the name it had then. Fixed at the
/// closing like the expected cash.
#[model]
pub struct ShiftMethodTotal {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub shift_id: Uuid,
    pub method_id: Uuid,
    pub name: String,
    pub total_minor: i64,
}

impl ShiftMethodTotal {
    /// The totals stored for each of `shifts`, by name.
    pub async fn of_shifts(
        shifts: impl IntoIterator<Item = Uuid>,
    ) -> laravel::Result<HashMap<Uuid, Vec<Self>>> {
        let mut totals = Self::query()
            .filter(Self::shift_id.is_in(shifts))
            .get()
            .await?;
        totals.sort_by_cached_key(|t| (t.name.to_lowercase(), t.method_id));
        let mut by_shift: HashMap<Uuid, Vec<Self>> = HashMap::new();
        for total in totals {
            by_shift.entry(total.shift_id).or_default().push(total);
        }
        Ok(by_shift)
    }

    /// What `method` had taken when `shift` closed; None while it is open.
    pub async fn at_closing(shift: &Shift, method: Uuid) -> laravel::Result<Option<i64>> {
        if shift.is_open() {
            return Ok(None);
        }
        let stored = Self::query()
            .filter(Self::shift_id.eq(shift.id))
            .filter(Self::method_id.eq(method))
            .first()
            .await?;
        Ok(Some(stored.map_or(0, |t| t.total_minor)))
    }
}
