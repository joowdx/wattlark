use laravel::str::Uuid;

use crate::models::{PaymentMethodVersion, Sale, SaleState, VoidHistory};
use crate::services::method_totals::MethodTotals;
use crate::support::shop_time;

/// One owner's sales of one of the shop's days made with no shift open (011 data-model.md).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoShiftDay {
    /// `YYYY-MM-DD` in the shop's zone.
    pub date: String,
    pub owner: Uuid,
    /// How many were recorded, voided ones too.
    pub sales: i64,
    /// Cash and the methods leave voided sales out.
    pub cash_minor: i64,
    pub methods: MethodTotals,
    pub voided_minor: i64,
    pub last_ms: i64,
}

impl NoShiftDay {
    /// `sales` by day and owner, the newest sale's group first.
    pub async fn of(sales: &[Sale], zone: &str) -> laravel::Result<Vec<Self>> {
        let voids = VoidHistory::of(&sales.iter().map(|s| s.id).collect::<Vec<_>>()).await?;
        let versions = PaymentMethodVersion::of_sales(sales).await?;
        let mut days: Vec<Self> = Vec::new();
        for sale in sales {
            let date = shop_time::local_text(sale.ts_ms, zone)?[..10].to_owned();
            let found = days
                .iter()
                .position(|d| d.owner == sale.recorded_by && d.date == date);
            let at = found.unwrap_or_else(|| {
                days.push(Self {
                    date,
                    owner: sale.recorded_by,
                    sales: 0,
                    cash_minor: 0,
                    methods: MethodTotals::default(),
                    voided_minor: 0,
                    last_ms: sale.ts_ms,
                });
                days.len() - 1
            });
            let voided = voids
                .get(&sale.id)
                .is_some_and(|h| h.state() == SaleState::Voided);
            days[at].count(sale, voided, sale.version_in(&versions));
        }
        days.sort_by_key(|d| std::cmp::Reverse(d.last_ms));
        Ok(days)
    }

    fn count(&mut self, sale: &Sale, voided: bool, version: Option<&PaymentMethodVersion>) {
        self.sales += 1;
        self.last_ms = self.last_ms.max(sale.ts_ms);
        match version {
            _ if voided => self.voided_minor += sale.total_minor,
            Some(version) => self.methods.add(version, sale.ts_ms, sale.total_minor),
            None => self.cash_minor += sale.total_minor,
        }
    }
}
