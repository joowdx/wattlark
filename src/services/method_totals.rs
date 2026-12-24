//! Money by payment method (015 research R10): the one place that adds it up, for any money taken.

use laravel::str::Uuid;

use crate::models::{PaymentMethod, PaymentMethodVersion};
use crate::services::money_taken::Taken;

/// What one method took, under the name it had when it last took money.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MethodTotal {
    pub method_id: Uuid,
    pub name: String,
    pub total_minor: i64,
    named_ms: i64,
}

/// The total of each method used, and of no other.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MethodTotals(Vec<MethodTotal>);

impl MethodTotals {
    /// Adds `total_minor` taken at `ts_ms` with `version`.
    pub fn add(&mut self, version: &PaymentMethodVersion, ts_ms: i64, total_minor: i64) {
        self.put(MethodTotal {
            method_id: version.method_id,
            name: version.name.clone(),
            total_minor,
            named_ms: ts_ms,
        });
    }

    pub fn merge(&mut self, other: &Self) {
        for total in &other.0 {
            self.put(total.clone());
        }
    }

    fn put(&mut self, new: MethodTotal) {
        let Some(total) = self.0.iter_mut().find(|t| t.method_id == new.method_id) else {
            self.0.push(new);
            return;
        };
        total.total_minor += new.total_minor;
        if new.named_ms >= total.named_ms {
            total.name = new.name;
            total.named_ms = new.named_ms;
        }
    }

    pub fn by_name(&self) -> Vec<&MethodTotal> {
        let mut totals: Vec<_> = self.0.iter().collect();
        totals.sort_by_cached_key(|t| (t.name.to_lowercase(), t.method_id));
        totals
    }

    /// What `method` took.
    pub fn of(&self, method: Uuid) -> i64 {
        let total = self.0.iter().find(|t| t.method_id == method);
        total.map_or(0, |t| t.total_minor)
    }
}

/// The money behind one method's total, the last taken first.
pub struct MethodSales {
    /// As the total has it, or the method's name now when it took nothing.
    pub name: String,
    pub total_minor: i64,
    pub taken: Vec<Taken>,
}

impl MethodSales {
    /// What of `taken` was paid by `method` and counts.
    pub async fn of(method: &PaymentMethod, mut taken: Vec<Taken>) -> laravel::Result<Self> {
        taken.retain(Taken::counts);
        let used = taken.iter().filter_map(Taken::version_id);
        let versions = PaymentMethodVersion::by_ids(used).await?;
        let mut totals = MethodTotals::default();
        taken.retain(|money| {
            let version = money.version_id().and_then(|id| versions.get(&id));
            let Some(version) = version.filter(|v| v.method_id == method.id) else {
                return false;
            };
            totals.add(version, money.ts_ms(), money.amount_minor());
            true
        });
        taken.sort_by_key(|t| std::cmp::Reverse((t.ts_ms(), t.sale.id)));
        let name = match totals.by_name().first() {
            Some(total) => total.name.clone(),
            None => method.current().await?.name,
        };
        Ok(Self {
            name,
            total_minor: totals.of(method.id),
            taken,
        })
    }
}
