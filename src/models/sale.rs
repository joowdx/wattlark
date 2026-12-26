mod shares;
mod sold_items;
mod totals;

use std::collections::HashMap;

use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::str::Uuid;
use serde::{Deserialize, Serialize};

use crate::models::{
    Asks, CatalogueItem, ItemKind, LaterPayment, NoPhoto, PaymentMethodVersion, Shift, ShiftPolicy,
    Shop, User,
};

pub use sold_items::{SoldItem, SoldPackage, TakenWith};
pub use totals::{ItemTotal, ItemTotals};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Payment {
    Cash,
    /// By a version of one of the shop's payment methods (015).
    Method,
    /// By a `LaterPayment`, up to the release of the order (014).
    Later,
}

/// Where a reference number came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum RefSource {
    Typed,
    /// Read from the photo of the receipt.
    Read,
    /// Read from the photo, then changed by the attendant.
    Corrected,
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
    /// The method as it was when the sale was made; None for cash.
    pub payment_version_id: Option<Uuid>,
    pub payment_ref: Option<String>,
    pub ref_source: Option<RefSource>,
    /// What the photo said, when the number was corrected.
    pub ref_read: Option<String>,
    /// The hash of the receipt's photo, which may arrive later or never.
    pub photo_sha256: Option<String>,
    pub amount_read_minor: Option<i64>,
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
    /// The names of a variant as sold, read by `SoldVariant` (025).
    pub variant: Option<String>,
    pub quantity: i64,
    pub unit_price_minor: i64,
    pub line_total_minor: i64,
    /// Whether it was a service followed in the queue (021).
    #[default]
    pub tracked: bool,
    /// As sold.
    #[default]
    pub asks_photo: Asks,
    pub no_photo: Option<NoPhoto>,
}

/// What was in the package of a line when it was sold, copied like the line itself (018).
#[model]
pub struct SaleLinePart {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub sale_line_id: Uuid,
    pub part_no: i64,
    pub item_id: Uuid,
    pub item_name: String,
    pub item_kind: ItemKind,
    pub variant: Option<String>,
    /// In one package.
    pub quantity: i64,
    /// The item's own price at the time of the sale.
    pub unit_price_minor: i64,
    /// The name of the choice it was picked in; None for a fixed part.
    pub choice_name: Option<String>,
    #[default]
    pub tracked: bool,
    #[default]
    pub asks_photo: Asks,
    pub no_photo: Option<NoPhoto>,
}

impl SaleLinePart {
    /// `parts` by the line they are of, in their order.
    pub fn by_line(mut parts: Vec<Self>) -> HashMap<Uuid, Vec<Self>> {
        parts.sort_by_key(|p| p.part_no);
        let mut of_line: HashMap<Uuid, Vec<Self>> = HashMap::new();
        for part in parts {
            of_line.entry(part.sale_line_id).or_default().push(part);
        }
        of_line
    }

    /// The parts of every package among `lines`.
    pub async fn of(lines: &[SaleLine]) -> laravel::Result<Vec<Self>> {
        let packages = lines.iter().filter(|l| l.item_kind == ItemKind::Package);
        Self::query()
            .filter(Self::sale_line_id.is_in(packages.map(|l| l.id)))
            .get()
            .await
    }

    /// The name of the package that each of the parts `ids` was sold in.
    pub async fn packages(
        ids: impl IntoIterator<Item = Uuid>,
    ) -> laravel::Result<HashMap<Uuid, String>> {
        let parts = Self::query().filter(Self::id.is_in(ids)).get().await?;
        let lines = SaleLine::query()
            .filter(SaleLine::id.is_in(parts.iter().map(|p| p.sale_line_id)))
            .get()
            .await?;
        let names: HashMap<Uuid, &str> =
            lines.iter().map(|l| (l.id, l.item_name.as_str())).collect();
        let named = |p: &Self| Some((p.id, (*names.get(&p.sale_line_id)?).to_owned()));
        Ok(parts.iter().filter_map(named).collect())
    }
}

impl Sale {
    /// The sale that `phone` recorded under `key`, its record's key.
    pub async fn recorded_on(phone: Uuid, key: &str) -> laravel::Result<Option<Self>> {
        Sale::query()
            .filter(Sale::phone_id.eq(phone))
            .filter(Sale::submit_key.eq(key.to_owned()))
            .first()
            .await
    }

    pub async fn lines(&self) -> laravel::Result<Vec<SaleLine>> {
        SaleLine::query()
            .filter(SaleLine::sale_id.eq(self.id))
            .order_by(SaleLine::line_no.asc())
            .get()
            .await
    }

    /// The one of `versions` this sale was paid by; None for cash.
    pub fn version_in<'a>(
        &self,
        versions: &'a HashMap<Uuid, PaymentMethodVersion>,
    ) -> Option<&'a PaymentMethodVersion> {
        versions.get(&self.payment_version_id?)
    }
}

/// A line a factory-made sale gets: item, quantity and unit price.
#[derive(Clone, Debug)]
pub struct LineSpec {
    pub item_id: Uuid,
    pub item_name: String,
    pub item_kind: ItemKind,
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

    /// Paid by `version`, with a typed reference.
    pub fn paid_by(self, version: &PaymentMethodVersion, reference: impl Into<String>) -> Self {
        let (id, reference) = (version.id, reference.into());
        self.state(move |sale, _| {
            sale.payment(Payment::Method)
                .payment_version_id(Some(id))
                .payment_ref(Some(&reference))
                .ref_source(Some(RefSource::Typed))
        })
    }

    /// An owner's sale recorded while no shift was open.
    pub fn no_shift(self) -> Self {
        self.state(|sale, _| sale.shift_id(None::<Uuid>))
    }

    /// Sets the total to the lines' sum and writes the lines after the sale,
    /// tracked as their items are.
    pub fn lines(self, lines: Vec<LineSpec>) -> Self {
        let total: i64 = lines.iter().map(|l| l.quantity * l.unit_price_minor).sum();
        self.state(move |sale, _| sale.total_minor(total))
            .after_creating(move |sale| {
                let lines = lines.clone();
                async move {
                    for (no, line) in (1..).zip(lines) {
                        let item = CatalogueItem::find_or_fail(line.item_id).await?;
                        create!(SaleLine {
                            shop_id: sale.shop_id,
                            sale_id: sale.id,
                            line_no: no,
                            item_id: line.item_id,
                            item_name: line.item_name,
                            item_kind: line.item_kind,
                            quantity: line.quantity,
                            unit_price_minor: line.unit_price_minor,
                            line_total_minor: line.quantity * line.unit_price_minor,
                            tracked: item.tracked,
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

    /// The owner voids any sale (003 AS3-6). An attendant asks about a sale in their own open shift;
    /// about one to be paid later while it is not paid, or was paid in that shift (014 FR-037).
    pub async fn request_void(user: &User, sale: &Sale) -> laravel::Result<Access> {
        if user.is_owner() || sale.payment != Payment::Later {
            return Self::view(user, sale).await;
        }
        let paid = LaterPayment::counted([sale.id]).await?.remove(&sale.id);
        let open = Shift::all_open(sale.shop_id).await?;
        let theirs = |s: &&Shift| ShiftPolicy::reach(user, s).allowed();
        let took = |s: &Shift| paid.as_ref().is_none_or(|p| p.shift_id == Some(s.id));
        Ok(if open.iter().filter(theirs).any(took) {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        })
    }
}
