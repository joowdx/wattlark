//! Money by payment method (015 research R10): the one place that adds it up, for any set of sales.

use laravel::str::Uuid;

use crate::models::{PaymentMethod, PaymentMethodVersion, Sale, SaleState, VoidHistory};

/// What one method took, under the name it had in the newest of the sales.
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
    /// Adds a sale of `total_minor` made at `ts_ms` with `version`.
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

/// The sales behind one method's total, newest first.
pub struct MethodSales {
    /// As the total has it, or the method's name now when nothing was sold by it.
    pub name: String,
    pub total_minor: i64,
    pub sales: Vec<Sale>,
}

impl MethodSales {
    /// Those of `sales` that were paid by `method` and are not voided.
    pub async fn of(method: &PaymentMethod, mut sales: Vec<Sale>) -> laravel::Result<Self> {
        let versions = PaymentMethodVersion::of_sales(&sales).await?;
        let ids: Vec<Uuid> = sales.iter().map(|s| s.id).collect();
        let voids = VoidHistory::of(&ids).await?;
        let voided = |s: &Sale| {
            let history = voids.get(&s.id);
            history.is_some_and(|h| h.state() == SaleState::Voided)
        };
        let mut totals = MethodTotals::default();
        sales.retain(|sale| match sale.version_in(&versions) {
            Some(version) if version.method_id == method.id && !voided(sale) => {
                totals.add(version, sale.ts_ms, sale.total_minor);
                true
            }
            _ => false,
        });
        sales.sort_by_key(|s| std::cmp::Reverse((s.ts_ms, s.id)));
        let name = match totals.by_name().first() {
            Some(total) => total.name.clone(),
            None => method.current().await?.name,
        };
        Ok(Self {
            name,
            total_minor: totals.of(method.id),
            sales,
        })
    }
}
