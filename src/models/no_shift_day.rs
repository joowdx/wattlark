use laravel::str::Uuid;

use crate::models::{PaymentMethodVersion, SaleState, VoidHistory};
use crate::services::method_totals::MethodTotals;
use crate::services::money_taken::Taken;
use crate::services::sales_periods::NoShift;
use crate::support::shop_time;

/// What one owner sold and took on one of the shop's days with no shift open (011 data-model.md).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoShiftDay {
    /// `YYYY-MM-DD` in the shop's zone.
    pub date: String,
    pub owner: Uuid,
    /// How many were recorded, voided ones too.
    pub sales: i64,
    /// The money taken that counts, also for sales of another day (014 FR-033).
    pub cash_minor: i64,
    pub methods: MethodTotals,
    pub voided_minor: i64,
    pub last_ms: i64,
}

impl NoShiftDay {
    /// What was sold and taken, by day and owner, the newest group first.
    pub async fn of(found: &NoShift, zone: &str) -> laravel::Result<Vec<Self>> {
        let ids: Vec<Uuid> = found.sales.iter().map(|s| s.id).collect();
        let voids = VoidHistory::of(&ids).await?;
        let used = found.taken.iter().filter_map(Taken::version_id);
        let versions = PaymentMethodVersion::by_ids(used).await?;
        let mut days: Vec<Self> = Vec::new();
        for sale in &found.sales {
            let day = Self::at(&mut days, sale.recorded_by, sale.ts_ms, zone)?;
            day.sales += 1;
            let state = voids.get(&sale.id).map(VoidHistory::state);
            if state == Some(SaleState::Voided) {
                day.voided_minor += sale.total_minor;
            }
        }
        for money in found.taken.iter().filter(|t| t.counts()) {
            let day = Self::at(&mut days, money.by(), money.ts_ms(), zone)?;
            match money.version_id().and_then(|id| versions.get(&id)) {
                Some(version) => day
                    .methods
                    .add(version, money.ts_ms(), money.amount_minor()),
                None => day.cash_minor += money.amount_minor(),
            }
        }
        days.sort_by_key(|d| std::cmp::Reverse(d.last_ms));
        Ok(days)
    }

    /// The day of `ts_ms` for `owner`, added to `days` when it is the first of it.
    fn at<'a>(
        days: &'a mut Vec<Self>,
        owner: Uuid,
        ts_ms: i64,
        zone: &str,
    ) -> laravel::Result<&'a mut Self> {
        let date = shop_time::local_text(ts_ms, zone)?[..10].to_owned();
        let found = days.iter().position(|d| d.owner == owner && d.date == date);
        let at = found.unwrap_or_else(|| {
            days.push(Self {
                date,
                owner,
                sales: 0,
                cash_minor: 0,
                methods: MethodTotals::default(),
                voided_minor: 0,
                last_ms: ts_ms,
            });
            days.len() - 1
        });
        let day = &mut days[at];
        day.last_ms = day.last_ms.max(ts_ms);
        Ok(day)
    }
}
