//! Which sales and which money a period or a day has: the one choice behind the owner's totals and behind the lists
//! those totals open (015 US4).

use laravel::str::Uuid;
use laravel::time::civil::Date;

use crate::models::{Sale, Shift, Shop};
use crate::services::money_taken::{self, Taken};
use crate::services::shift_places;
use crate::support::shop_time;

/// The shifts opened in a range of a shop's days, newest first, and what was sold and taken in it
/// with no shift open. One attendant's period has none of that: only the owner works with no shift.
#[derive(Default)]
pub struct SalesPeriod {
    pub shifts: Vec<Shift>,
    pub no_shift: NoShift,
}

/// The sales made and the money taken with no shift open, the first first.
#[derive(Default)]
pub struct NoShift {
    pub sales: Vec<Sale>,
    pub taken: Vec<Taken>,
}

impl NoShift {
    async fn between(
        shop: Uuid,
        from_ms: Option<i64>,
        to_ms: Option<i64>,
    ) -> laravel::Result<Self> {
        let sales = shift_places::no_shift(shop, from_ms, to_ms).await?;
        let taken = money_taken::no_shift(shop, from_ms, to_ms, &sales).await?;
        Ok(Self { sales, taken })
    }

    /// That of `day`: `owner`'s, or everyone's.
    pub async fn on(shop: &Shop, day: Date, owner: Option<Uuid>) -> laravel::Result<Self> {
        let (from_ms, to_ms) = shop_time::local_range_ms(Some(day), Some(day), &shop.time_zone)?;
        let mut found = Self::between(shop.id, from_ms, to_ms).await?;
        let theirs = |by: Uuid| owner.is_none_or(|id| id == by);
        found.sales.retain(|s| theirs(s.recorded_by));
        found.taken.retain(|t| theirs(t.by()));
        Ok(found)
    }
}

impl SalesPeriod {
    pub async fn load(
        shop: &Shop,
        (from, to): (Option<Date>, Option<Date>),
        attendant: Option<Uuid>,
    ) -> laravel::Result<Self> {
        let (from_ms, to_ms) = shop_time::local_range_ms(from, to, &shop.time_zone)?;
        let no_shift = match attendant {
            Some(_) => NoShift::default(),
            None => NoShift::between(shop.id, from_ms, to_ms).await?,
        };
        Ok(Self {
            shifts: opened(shop.id, attendant, from_ms, to_ms).await?,
            no_shift,
        })
    }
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
    /// The money the figure is of, and the shifts that took it. That of a shift leaves out what was
    /// taken after it closed, as its closing did; a period has it too.
    pub async fn taken(&self, shop: &Shop) -> laravel::Result<(Vec<Taken>, Vec<Shift>)> {
        match self {
            Self::Shift(shift) => {
                let shifts = vec![Shift::clone(shift)];
                let mut taken = in_shifts(&shifts).await?;
                taken.retain(|t| !t.after_closing);
                Ok((taken, shifts))
            }
            Self::Day { day, owner } => {
                let found = NoShift::on(shop, *day, *owner).await?;
                Ok((found.taken, Vec::new()))
            }
            Self::Period { days, attendant } => {
                let period = SalesPeriod::load(shop, *days, *attendant).await?;
                let mut taken = in_shifts(&period.shifts).await?;
                taken.extend(period.no_shift.taken);
                Ok((taken, period.shifts))
            }
        }
    }
}

async fn in_shifts(shifts: &[Shift]) -> laravel::Result<Vec<Taken>> {
    let sales = shift_places::sales_of(shifts).await?;
    money_taken::in_shifts(shifts, &sales).await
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
