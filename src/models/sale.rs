use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::str::Uuid;
use serde::{Deserialize, Serialize};

use crate::models::{ItemKind, SaleState, Shift, ShiftPolicy, Shop, User, VoidHistory};
use crate::support::shop_time;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Payment {
    Cash,
    Gcash,
}

/// One recorded sale. Never changed or deleted; a mistake is voided (003 research R4).
#[model]
pub struct Sale {
    pub id: Uuid,
    pub shop_id: Uuid,
    /// The shop's open shift when it was recorded; None for an owner's sale with none open.
    pub shift_id: Option<Uuid>,
    pub recorded_by: Uuid,
    /// When it was made.
    pub ts_ms: i64,
    /// When the server got it; later than `ts_ms` for a sale made offline (013).
    pub arrived_ms: i64,
    pub time_certain: bool,
    pub payment: Payment,
    pub gcash_ref: Option<String>,
    pub total_minor: i64,
    pub submit_key: String,
    /// The phone the sale was recorded on; None at the browser counter.
    pub phone_id: Option<Uuid>,

    #[belongs_to]
    pub shop: BelongsTo<Shop>,
    #[belongs_to]
    pub shift: BelongsTo<Option<Shift>>,
    #[belongs_to(foreign_key = "recorded_by")]
    pub recorder: BelongsTo<User>,
}

/// A line of a sale; the item's name, kind and price are copied so later edits never rewrite it.
#[model]
pub struct SaleLine {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub sale_id: Uuid,
    pub line_no: i64,
    pub item_id: Uuid,
    pub item_name: String,
    pub item_kind: ItemKind,
    pub machine_id: Option<Uuid>,
    pub quantity: i64,
    pub unit_price_minor: i64,
    pub line_total_minor: i64,
}

impl Sale {
    pub async fn lines(&self) -> laravel::Result<Vec<SaleLine>> {
        SaleLine::query()
            .filter(SaleLine::sale_id.eq(self.id))
            .order_by(SaleLine::line_no.asc())
            .get()
            .await
    }
}

/// One owner's sales of one of the shop's days made with no shift open (011 data-model.md).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoShiftDay {
    /// `YYYY-MM-DD` in the shop's zone.
    pub date: String,
    pub owner: Uuid,
    /// How many were recorded, voided ones too.
    pub sales: i64,
    /// Cash and GCash leave voided sales out.
    pub cash_minor: i64,
    pub gcash_minor: i64,
    pub voided_minor: i64,
    pub last_ms: i64,
}

impl NoShiftDay {
    /// `sales` by day and owner, the newest sale's group first.
    pub async fn of(sales: &[Sale], zone: &str) -> laravel::Result<Vec<Self>> {
        let voids = VoidHistory::of(&sales.iter().map(|s| s.id).collect::<Vec<_>>()).await?;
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
                    gcash_minor: 0,
                    voided_minor: 0,
                    last_ms: sale.ts_ms,
                });
                days.len() - 1
            });
            let day = &mut days[at];
            day.sales += 1;
            day.last_ms = day.last_ms.max(sale.ts_ms);
            let voided = voids
                .get(&sale.id)
                .is_some_and(|h| h.state() == SaleState::Voided);
            *match (voided, sale.payment) {
                (true, _) => &mut day.voided_minor,
                (false, Payment::Cash) => &mut day.cash_minor,
                (false, Payment::Gcash) => &mut day.gcash_minor,
            } += sale.total_minor;
        }
        days.sort_by_key(|d| std::cmp::Reverse(d.last_ms));
        Ok(days)
    }
}

/// What one item sold over a range (003 data-model.md "Item totals").
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ItemTotal {
    pub item_id: Uuid,
    /// The name on the item's newest line in the range.
    pub name: String,
    pub kind: ItemKind,
    pub quantity: i64,
    pub amount_minor: i64,
}

impl Sale {
    /// `shop`'s sales made with no shift open from `from_ms` until `to_ms`, oldest first.
    pub async fn no_shift(
        shop: Uuid,
        from_ms: Option<i64>,
        to_ms: Option<i64>,
    ) -> laravel::Result<Vec<Self>> {
        let mut sales = Self::query()
            .filter(Self::shop_id.eq(shop))
            .filter(Self::shift_id.is_null());
        if let Some(from) = from_ms {
            sales = sales.filter(Self::ts_ms.ge(from));
        }
        if let Some(to) = to_ms {
            sales = sales.filter(Self::ts_ms.lt(to));
        }
        sales.order_by(Self::ts_ms).order_by(Self::id).get().await
    }

    /// Each item's quantity and amount over `shop`'s sales from `from_ms` until `to_ms`, voided
    /// sales left out, sorted by name.
    pub async fn item_totals(
        shop: Uuid,
        from_ms: Option<i64>,
        to_ms: Option<i64>,
    ) -> laravel::Result<Vec<ItemTotal>> {
        let mut sales = Sale::query().filter(Sale::shop_id.eq(shop));
        if let Some(from) = from_ms {
            sales = sales.filter(Sale::ts_ms.ge(from));
        }
        if let Some(to) = to_ms {
            sales = sales.filter(Sale::ts_ms.lt(to));
        }
        let sales = sales.get().await?;
        let voids = VoidHistory::of(&sales.iter().map(|s| s.id).collect::<Vec<_>>()).await?;
        let counted: std::collections::HashMap<Uuid, i64> = sales
            .iter()
            .filter(|s| {
                voids
                    .get(&s.id)
                    .is_none_or(|h| h.state() != SaleState::Voided)
            })
            .map(|s| (s.id, s.ts_ms))
            .collect();
        let mut lines = SaleLine::query()
            .filter(SaleLine::sale_id.is_in(counted.keys().copied()))
            .get()
            .await?;
        lines.sort_by_key(|l| (counted[&l.sale_id], l.line_no));
        let mut totals: Vec<ItemTotal> = Vec::new();
        for line in lines {
            match totals.iter_mut().find(|t| t.item_id == line.item_id) {
                Some(t) => {
                    t.name = line.item_name;
                    t.quantity += line.quantity;
                    t.amount_minor += line.line_total_minor;
                }
                None => totals.push(ItemTotal {
                    item_id: line.item_id,
                    name: line.item_name,
                    kind: line.item_kind,
                    quantity: line.quantity,
                    amount_minor: line.line_total_minor,
                }),
            }
        }
        totals.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(totals)
    }
}

/// A line a factory-made sale gets: item, machine (None for goods), quantity and unit price.
#[derive(Clone, Debug)]
pub struct LineSpec {
    pub item_id: Uuid,
    pub item_name: String,
    pub item_kind: ItemKind,
    pub machine_id: Option<Uuid>,
    pub quantity: i64,
    pub unit_price_minor: i64,
}

#[factory(Sale)]
pub struct SaleFactory;

impl SaleFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Sale> {
        let now = crate::support::now_ms();
        create!(Sale {
            shop: Shop::factory(),
            shift: Shift::factory(),
            recorder: User::factory(),
            ts_ms: now,
            arrived_ms: now,
            time_certain: true,
            payment: Payment::Cash,
            total_minor: 100,
            submit_key: laravel::str::random(32),
        })
    }

    pub fn gcash(self, reference: impl Into<String>) -> Self {
        let reference = reference.into();
        self.state(move |sale, _| sale.payment(Payment::Gcash).gcash_ref(Some(&reference)))
    }

    /// An owner's sale recorded while no shift was open.
    pub fn no_shift(self) -> Self {
        self.state(|sale, _| sale.shift_id(None::<Uuid>))
    }

    /// Sets the total to the lines' sum and writes the lines after the sale.
    pub fn lines(self, lines: Vec<LineSpec>) -> Self {
        let total: i64 = lines.iter().map(|l| l.quantity * l.unit_price_minor).sum();
        self.state(move |sale, _| sale.total_minor(total))
            .after_creating(move |sale| {
                let lines = lines.clone();
                async move {
                    for (no, line) in (1..).zip(lines) {
                        create!(SaleLine {
                            shop_id: sale.shop_id,
                            sale_id: sale.id,
                            line_no: no,
                            item_id: line.item_id,
                            item_name: line.item_name,
                            item_kind: line.item_kind,
                            machine_id: line.machine_id,
                            quantity: line.quantity,
                            unit_price_minor: line.unit_price_minor,
                            line_total_minor: line.quantity * line.unit_price_minor,
                        })
                        .await?;
                    }
                    Ok(())
                }
            })
    }
}

/// A sale is within reach when its shift is (003 research R12).
pub struct SalePolicy;

#[policy]
impl SalePolicy {
    pub async fn view(user: &User, sale: &Sale) -> laravel::Result<Access> {
        if user.is_owner() {
            return Ok(Access::allow());
        }
        let shift = match sale.shift_id {
            Some(id) => Shift::find(id).await?,
            None => None,
        };
        Ok(match shift {
            Some(shift) => ShiftPolicy::reach(user, &shift),
            None => Access::deny_as_not_found(),
        })
    }

    /// An attendant voids only in their own open shift; the owner voids any sale (AS3-6).
    pub async fn request_void(user: &User, sale: &Sale) -> laravel::Result<Access> {
        Self::view(user, sale).await
    }
}
