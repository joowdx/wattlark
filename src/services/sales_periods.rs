//! Which sales a period or a day has: the one choice behind the owner's totals and behind the lists
//! those totals open (015 US4).

use laravel::str::Uuid;
use laravel::time::civil::Date;

use crate::models::{Sale, Shift, Shop};
use crate::services::shift_totals;
use crate::support::shop_time;

/// The shifts opened in a range of a shop's days, newest first, and the sales made in it with no
/// shift open. One attendant's period has no such sales: only the owner makes them.
#[derive(Default)]
pub struct SalesPeriod {
    pub shifts: Vec<Shift>,
    pub no_shift: Vec<Sale>,
}

impl SalesPeriod {
    pub async fn load(
        shop: &Shop,
        (from, to): (Option<Date>, Option<Date>),
        attendant: Option<Uuid>,
    ) -> laravel::Result<Self> {
        let (from_ms, to_ms) = shop_time::local_range_ms(from, to, &shop.time_zone)?;
        let no_shift = match attendant {
            Some(_) => Vec::new(),
            None => shift_totals::no_shift(shop.id, from_ms, to_ms).await?,
        };
        Ok(Self {
            shifts: opened(shop.id, attendant, from_ms, to_ms).await?,
            no_shift,
        })
    }

    /// Every sale of the period, those made after a shift's closing too.
    async fn sales(&self) -> laravel::Result<Vec<Sale>> {
        let placed = shift_totals::sales_of(&self.shifts).await?.into_iter();
        let in_shifts = placed.map(|p| p.sale);
        Ok(in_shifts.chain(self.no_shift.iter().cloned()).collect())
    }
}

/// The sales of `day` made with no shift open: `owner`'s, or everyone's.
pub async fn no_shift_on(
    shop: &Shop,
    day: Date,
    owner: Option<Uuid>,
) -> laravel::Result<Vec<Sale>> {
    let (from_ms, to_ms) = shop_time::local_range_ms(Some(day), Some(day), &shop.time_zone)?;
    let mut sales = shift_totals::no_shift(shop.id, from_ms, to_ms).await?;
    sales.retain(|s| owner.is_none_or(|id| s.recorded_by == id));
    Ok(sales)
}

/// What a figure adds up: a shift, a day's sales with no shift, or a period.
pub enum Within {
    Shift(Box<Shift>),
    Day {
        day: Date,
        owner: Option<Uuid>,
    },
    Period {
        days: (Option<Date>, Option<Date>),
        attendant: Option<Uuid>,
    },
}

impl Within {
    /// The sales the figure is of, and the shifts they are in.
    pub async fn sales(&self, shop: &Shop) -> laravel::Result<(Vec<Sale>, Vec<Shift>)> {
        match self {
            Self::Shift(shift) => {
                let shifts = vec![Shift::clone(shift)];
                let placed = shift_totals::sales_of(&shifts).await?.into_iter();
                let counted = placed.filter(|p| !p.after_closing).map(|p| p.sale);
                Ok((counted.collect(), shifts))
            }
            Self::Day { day, owner } => Ok((no_shift_on(shop, *day, *owner).await?, Vec::new())),
            Self::Period { days, attendant } => {
                let period = SalesPeriod::load(shop, *days, *attendant).await?;
                Ok((period.sales().await?, period.shifts))
            }
        }
    }
}

async fn opened(
    shop: Uuid,
    attendant: Option<Uuid>,
    from_ms: Option<i64>,
    to_ms: Option<i64>,
) -> laravel::Result<Vec<Shift>> {
    let mut query = Shift::query().filter(Shift::shop_id.eq(shop));
    if let Some(id) = attendant {
        query = query.filter(Shift::opened_by.eq(id));
    }
    if let Some(from) = from_ms {
        query = query.filter(Shift::opened_ms.ge(from));
    }
    if let Some(to) = to_ms {
        query = query.filter(Shift::opened_ms.lt(to));
    }
    query
        .order_by(Shift::opened_ms.desc())
        .order_by(Shift::id.desc())
        .get()
        .await
}
