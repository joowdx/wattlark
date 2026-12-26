//! The payments that the owner looks at, and what they add up to (026 research R4).

use std::collections::{HashMap, HashSet};

use laravel::db::{Builder, col};
use laravel::str::Uuid;
use laravel::time::civil::Date;

use crate::models::{PaymentMethodVersion, Shop};
use crate::services::money_taken::Taken;
use crate::services::payment_rows::{
    Column, PaymentRows, needs_a_look, not_received, one_of, paid_on,
};
use crate::services::payment_search::Number;
use crate::services::sales_periods::Within;

/// Where the payments come from.
pub enum Of {
    /// Made on these days.
    Days((Option<Date>, Option<Date>)),
    /// Those behind a figure.
    Figure(Within),
    /// Those with this number, of any day, paid by anything.
    Number(Number),
    Nothing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaidBy {
    Cash,
    Method(Uuid),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Show {
    All,
    /// Those that need a look.
    Look,
    /// Those not ticked as received.
    Open,
}

/// The payments of one filter. Those that do not count are in the list, and in no sum.
pub struct PaymentList {
    pub rows: PaymentRows,
    /// Without `show`.
    any: Builder,
    show: Show,
}

/// What the payments of a list add up to.
pub struct PaymentTotals {
    pub cash_minor: i64,
    /// Every method that took something.
    pub methods: Vec<(Uuid, i64)>,
    /// All that are shown.
    pub count: u64,
    /// Not received, whatever is shown: how many and how much.
    pub open: u64,
    pub open_minor: i64,
    /// How many need a look, whatever is shown.
    pub look: u64,
}

impl PaymentList {
    pub async fn of(
        shop: &Shop,
        of: &Of,
        paid_by: Option<PaidBy>,
        show: Show,
    ) -> laravel::Result<Self> {
        let rows = PaymentRows::of(shop.id).await?;
        let any = match of {
            Of::Days(days) => paid_on(rows.query(), shop, *days)?,
            Of::Figure(within) => {
                let (taken, _) = within.taken(shop).await?;
                rows.query()
                    .filter(one_of(Column::Payment, taken.iter().map(Taken::id)))
            }
            Of::Number(number) => rows.query().filter(number.found()),
            Of::Nothing => rows.query().filter(one_of(Column::Payment, [])),
        };
        let (paid_by, show) = match of {
            Of::Number(_) => (None, Show::All),
            _ => (paid_by, show),
        };
        let any = match paid_by {
            None => any,
            Some(PaidBy::Cash) => any.filter(col("version_id").is_null()),
            Some(PaidBy::Method(id)) => any.filter(col("method_id").eq(id)),
        };
        Ok(Self { rows, any, show })
    }

    pub fn shown(&self) -> Builder {
        match self.show {
            Show::All => self.any.clone(),
            Show::Look => self.counting().filter(needs_a_look()),
            Show::Open => self.counting().filter(not_received()),
        }
    }

    fn counting(&self) -> Builder {
        self.any.clone().filter(self.rows.counts())
    }

    pub async fn totals(&self) -> laravel::Result<PaymentTotals> {
        let sums: Vec<(Option<Uuid>, i64)> = self
            .shown()
            .filter(self.rows.counts())
            .select((col("method_id"), col("amount_minor").sum()))
            .group_by(["method_id"])
            .get()
            .await?;
        let cash = sums.iter().find(|(method, _)| method.is_none());
        let open = self.counting().filter(not_received());
        Ok(PaymentTotals {
            cash_minor: cash.map_or(0, |(_, sum)| *sum),
            methods: sums
                .iter()
                .filter_map(|(m, sum)| Some(((*m)?, *sum)))
                .collect(),
            count: self.shown().count().await?,
            open: open.clone().count().await?,
            open_minor: open.sum::<i64>("amount_minor").await?.unwrap_or(0),
            look: self.counting().filter(needs_a_look()).count().await?,
        })
    }
}

/// What each method of a shop is called now, or was when it was deleted.
pub struct MethodNames {
    on: Vec<Uuid>,
    names: HashMap<Uuid, String>,
}

impl MethodNames {
    pub async fn load(shop: Uuid) -> laravel::Result<Self> {
        let versions = PaymentMethodVersion::query()
            .filter(PaymentMethodVersion::shop_id.eq(shop))
            .order_by(PaymentMethodVersion::from_ms)
            .get()
            .await?;
        let on = versions
            .iter()
            .filter(|v| v.active && v.superseded_ms.is_none());
        Ok(Self {
            on: on.map(|v| v.method_id).collect(),
            names: versions
                .into_iter()
                .map(|v| (v.method_id, v.name))
                .collect(),
        })
    }

    pub fn of(&self, method: Uuid) -> &str {
        self.names.get(&method).map_or("", String::as_str)
    }

    /// Whether it is, or was, a method of the shop.
    pub fn has(&self, method: Uuid) -> bool {
        self.names.contains_key(&method)
    }

    /// Those that are on or that something was paid by.
    pub async fn used(&self, rows: &PaymentRows) -> laravel::Result<HashSet<Uuid>> {
        let paid = rows.query().filter(!col("method_id").is_null());
        let paid = paid.distinct().pluck::<Uuid>("method_id").await?;
        Ok(self.on.iter().copied().chain(paid).collect())
    }
}
