//! A payment, the same wherever it is shown (026 contracts/owner-web.md "A payment").

use std::collections::{HashMap, HashSet};

use laravel::prelude::*;
use laravel::str::Uuid;
use serde::Serialize;

use super::account_refs::AccountRef;
use super::later_payments::LaterDetail;
use super::paid_sales::PaidSale;
use super::payment_doubts::{Beside, OtherPayment, PaymentDoubt};
use super::receipt_infos::ReceiptInfo;
use super::sales::VoidInfo;
use super::{MethodRef, MoneyResource};
use crate::models::{
    PaymentCode, PaymentMethodVersion, Payments, Phone, PhotoState, Receipt, RefSource, Shop,
    UndoState, User,
};
use crate::services::money_taken::Left;
use crate::services::old_details::MethodHistory;
use crate::services::payment_rows::{Column, PaymentRow, PaymentRows, one_of};
use crate::services::receipt_photos;
use crate::support::{Money, now_ms};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PaymentState {
    Counted,
    Undone,
    Voided,
    /// Another one was made first (014 research R11).
    Double,
}

impl From<Option<Left>> for PaymentState {
    fn from(left: Option<Left>) -> Self {
        match left {
            None => Self::Counted,
            Some(Left::Undone(_)) => Self::Undone,
            Some(Left::Voided(_)) => Self::Voided,
            Some(Left::Double) => Self::Double,
        }
    }
}

/// The owner saw it in the account.
#[derive(Clone, Debug, Serialize)]
pub struct ReceivedInfo {
    pub by: String,
    pub ts_ms: i64,
}

#[derive(Clone, Debug, Serialize)]
pub struct PaymentResource {
    /// Of the later payment, or of the sale when it was paid at once.
    pub id: Uuid,
    pub sale_id: Uuid,
    pub sale_url: String,
    pub later: bool,
    pub ts_ms: i64,
    pub arrived_ms: i64,
    pub time_certain: bool,
    pub name: String,
    pub sold: String,
    /// Under the name it had then; none for cash.
    pub method: Option<MethodRef>,
    pub account: Option<AccountRef>,
    pub amount: MoneyResource,
    pub reference: Option<String>,
    pub ref_source: Option<RefSource>,
    pub ref_read: Option<String>,
    pub photo: PhotoState,
    pub photo_url: Option<String>,
    pub receipt: Option<ReceiptInfo>,
    pub doubts: Vec<PaymentDoubt>,
    pub state: PaymentState,
    /// The method was changed before it was paid.
    pub old_details: bool,
    /// The method was deleted before it arrived.
    pub deleted_method: bool,
    pub by: String,
    pub device: Option<String>,
    pub by_owner: bool,
    /// By someone else than who sold it.
    pub taken_by_other: bool,
    /// The requests to take it back, the newest first.
    pub undos: Vec<VoidInfo>,
    pub can_undo: bool,
    pub received: Option<ReceivedInfo>,
    /// The shift that took it; none when the owner took it with no shift open.
    #[serde(skip)]
    pub shift_id: Option<Uuid>,
    #[serde(skip)]
    pub key: String,
    #[serde(skip)]
    pub undo: UndoState,
    /// It pays its sale, or did until that was voided.
    #[serde(skip)]
    pub pays: bool,
}

impl PaymentResource {
    /// One for each of `rows`, in their order, as `viewer` sees them.
    pub async fn many(
        rows: Vec<PaymentRow>,
        all: &PaymentRows,
        viewer: &User,
        shop: &Shop,
    ) -> laravel::Result<Vec<Self>> {
        if rows.is_empty() {
            return Ok(Vec::new());
        }
        let mut known = Known::of(&rows, all, viewer, shop).await?;
        rows.into_iter()
            .map(|row| known.payment(row, all))
            .collect()
    }

    /// By sale, every payment made for each of `sales`, the first made first.
    pub(super) async fn of_sales(
        sales: Vec<Uuid>,
        viewer: &User,
        shop: &Shop,
    ) -> laravel::Result<HashMap<Uuid, Vec<Self>>> {
        let all = PaymentRows::of(shop.id).await?;
        let query = all.query().filter(one_of(Column::Sale, sales));
        let query = query.order_by("ts_ms").order_by("arrived_ms");
        let rows = query.order_by("id").get().await?;
        let mut by_sale: HashMap<Uuid, Vec<Self>> = HashMap::new();
        for payment in Self::many(rows, &all, viewer, shop).await? {
            by_sale.entry(payment.sale_id).or_default().push(payment);
        }
        Ok(by_sale)
    }
}

/// What some payments need besides their rows, read once for all.
struct Known<'a> {
    shop: &'a Shop,
    viewer: &'a User,
    sales: HashMap<Uuid, PaidSale>,
    /// The sale of each payment that another one has the number of.
    twins: HashMap<Uuid, Uuid>,
    later: HashMap<Uuid, LaterDetail>,
    versions: HashMap<Uuid, PaymentMethodVersion>,
    history: MethodHistory,
    codes: HashMap<Uuid, PaymentCode>,
    photos: HashMap<Uuid, PhotoState>,
    people: HashMap<Uuid, String>,
    owners: HashSet<Uuid>,
    devices: HashMap<Uuid, String>,
}

impl<'a> Known<'a> {
    async fn of(
        rows: &[PaymentRow],
        all: &PaymentRows,
        viewer: &'a User,
        shop: &'a Shop,
    ) -> laravel::Result<Self> {
        let twins: Vec<Uuid> = rows.iter().filter_map(|r| r.twin_id).collect();
        let twins: Vec<PaymentRow> = match twins.is_empty() {
            true => Vec::new(),
            false => {
                let twins = all.query().filter(one_of(Column::Payment, twins));
                twins.get().await?
            }
        };
        let sales: HashSet<Uuid> = rows.iter().chain(&twins).map(|r| r.sale_id).collect();
        let paid_later = rows.iter().filter(|r| r.later_payment_id.is_some());
        let payments = Payments::of(paid_later.map(|r| r.sale_id).collect::<HashSet<_>>()).await?;
        let versions = rows.iter().filter_map(|r| r.version_id);
        let versions = PaymentMethodVersion::by_ids(versions).await?;
        let receipts: Vec<Receipt<'_>> = rows.iter().map(receipt).collect();
        let people = rows.iter().map(|r| r.user_id);
        let people = people.chain(rows.iter().filter_map(|r| r.received_by));
        let devices = rows.iter().filter_map(|r| r.phone_id);
        Ok(Self {
            sales: PaidSale::of(sales.into_iter().collect(), shop).await?,
            twins: twins.into_iter().map(|t| (t.id, t.sale_id)).collect(),
            later: LaterDetail::of(&payments, viewer).await?,
            history: MethodHistory::of(versions.values()).await?,
            codes: PaymentCode::of_versions(versions.values()).await?,
            photos: receipt_photos::states(&receipts, now_ms()).await?,
            people: User::names(people.collect::<Vec<_>>()).await?,
            owners: User::owner_ids().await?,
            devices: Phone::names(devices.collect::<Vec<_>>()).await?,
            versions,
            shop,
            viewer,
        })
    }

    fn payment(&mut self, row: PaymentRow, all: &PaymentRows) -> laravel::Result<PaymentResource> {
        let later = row.later_payment_id.and_then(|id| self.later.remove(&id));
        let doubts = self.doubts(&row)?;
        let about = self.sales.get(&row.sale_id).or_abort(500)?;
        let version = row.version_id.and_then(|id| self.versions.get(&id));
        let photo = self.photos.get(&row.id).copied().unwrap_or_default();
        let kind = if later.is_some() { "payments" } else { "sales" };
        let name = |user: Uuid| self.people.get(&user).cloned().unwrap_or_default();
        let shows_tick = self.viewer.is_owner() && row.received && version.is_some();
        let received = shows_tick.then(|| row.received_by.zip(row.received_ms));
        Ok(PaymentResource {
            id: row.id,
            sale_id: row.sale_id,
            sale_url: about.url.clone(),
            later: later.is_some(),
            ts_ms: row.ts_ms,
            arrived_ms: row.arrived_ms,
            time_certain: row.time_certain,
            name: about.name.clone(),
            sold: about.sold.clone(),
            method: version.map(MethodRef::from),
            account: version.and_then(|v| AccountRef::new(v, &self.codes)),
            amount: self.money(row.amount_minor),
            photo,
            photo_url: (photo == PhotoState::Here).then(|| format!("/{kind}/{}/photo", row.id)),
            receipt: ReceiptInfo::of(&row, &self.shop.currency),
            doubts,
            state: all.left(row.id).into(),
            old_details: version.is_some_and(|v| self.history.were_old(v, row.ts_ms)),
            deleted_method: version.is_some_and(|v| self.history.is_deleted(v)),
            by: name(row.user_id),
            device: row.phone_id.and_then(|id| self.devices.get(&id).cloned()),
            by_owner: self.owners.contains(&row.user_id),
            taken_by_other: later.is_some() && row.user_id != about.sale.recorded_by,
            received: received.flatten().map(|(by, ts_ms)| ReceivedInfo {
                by: name(by),
                ts_ms,
            }),
            reference: row.payment_ref,
            ref_source: row.ref_source,
            ref_read: row.ref_read,
            shift_id: later.as_ref().map_or(about.sale.shift_id, |l| l.shift_id),
            can_undo: later.as_ref().is_some_and(|l| l.can_undo),
            undo: later.as_ref().map_or(UndoState::None, |l| l.undo),
            pays: later.as_ref().is_none_or(|l| l.pays),
            key: later
                .as_ref()
                .map_or(&about.sale.submit_key, |l| &l.key)
                .clone(),
            undos: later.map(|l| l.undos).unwrap_or_default(),
        })
    }

    fn doubts(&self, row: &PaymentRow) -> laravel::Result<Vec<PaymentDoubt>> {
        let version = row.version_id.and_then(|id| self.versions.get(&id));
        let account = version.and_then(|v| AccountRef::new(v, &self.codes));
        let twin = row.twin_id.and_then(|id| {
            let name = self.sales.get(self.twins.get(&id)?)?.name.clone();
            Some(OtherPayment { id, name })
        });
        let beside = Beside {
            shop: self.shop,
            method: version.map(|v| v.name.as_str()),
            account: account.as_ref(),
            twin,
        };
        PaymentDoubt::of(row, beside)
    }

    fn money(&self, minor: i64) -> MoneyResource {
        MoneyResource::new(Money(minor), &self.shop.currency)
    }
}

fn receipt(row: &PaymentRow) -> Receipt<'_> {
    Receipt {
        shop_id: row.shop_id,
        sale_id: row.sale_id,
        payment_id: row.later_payment_id,
        photo_sha256: row.photo_sha256.as_deref(),
        taken_ms: row.ts_ms,
    }
}
