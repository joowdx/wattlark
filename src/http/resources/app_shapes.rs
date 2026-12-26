//! The attendant API's shapes (010 attendant-api.md "Shapes").

use laravel::str::Uuid;
use serde::Serialize;

use super::sale_orders::SaleOrders;
use super::{AppExtraSale, AppMethodTotal};
use crate::models::{IDLE_LIMIT_MS, Phone, Shift, ShiftMethodTotal, Shop, User, VoidRequest};

#[derive(Debug, Serialize)]
pub struct Named {
    pub id: Uuid,
    pub name: String,
}

impl From<&User> for Named {
    fn from(user: &User) -> Self {
        Self {
            id: user.id,
            name: user.username.clone(),
        }
    }
}

impl From<&Phone> for Named {
    fn from(phone: &Phone) -> Self {
        Self {
            id: phone.id,
            name: phone.name.clone(),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct AppShop {
    pub id: Uuid,
    pub name: String,
    pub currency: String,
    pub time_zone: String,
}

impl From<Shop> for AppShop {
    fn from(shop: Shop) -> Self {
        Self {
            id: shop.id,
            name: shop.name,
            currency: shop.currency,
            time_zone: shop.time_zone,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct AppShift {
    pub id: Uuid,
    /// The app's own key for it; none when it was opened on the web.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    pub opened_ms: i64,
    pub opened_by: Named,
    pub float_minor: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub closed_ms: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub counted_minor: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_minor: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub methods: Option<Vec<AppMethodTotal>>,
}

impl AppShift {
    pub async fn load(shift: Shift) -> laravel::Result<Self> {
        let opener = User::find_or_fail(shift.opened_by).await?;
        let methods = if shift.is_open() {
            None
        } else {
            let mut stored = ShiftMethodTotal::of_shifts([shift.id]).await?;
            let stored = stored.remove(&shift.id).unwrap_or_default();
            Some(stored.into_iter().map(AppMethodTotal::from).collect())
        };
        Ok(Self {
            id: shift.id,
            key: shift.opened_key,
            opened_ms: shift.opened_ms,
            opened_by: (&opener).into(),
            float_minor: shift.float_minor,
            closed_ms: shift.closed_ms,
            counted_minor: shift.counted_minor,
            expected_minor: shift.expected_minor,
            methods,
        })
    }
}

/// A void waiting for the owner's answer.
#[derive(Debug, Serialize)]
pub struct AppVoidRequest {
    pub id: Uuid,
    pub sale_id: Uuid,
    pub reason: String,
    pub ts_ms: i64,
    /// What was added to the order of the sale later: an approval voids it too (024 AS8-9).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub also: Vec<AppExtraSale>,
}

impl AppVoidRequest {
    pub async fn load(request: VoidRequest, currency: &str) -> laravel::Result<Self> {
        let mut extras = SaleOrders::of(&[request.sale_id], currency).await?;
        let extras = extras.take(request.sale_id).order_additions.into_iter();
        Ok(Self {
            id: request.id,
            sale_id: request.sale_id,
            reason: request.reason,
            ts_ms: request.ts_ms,
            also: extras.filter(|e| !e.voided).map(Into::into).collect(),
        })
    }
}

/// `GET /me`: who is signed in, on which phone, in which shop, and their open shift,
/// or else the one open there.
#[derive(Debug, Serialize)]
pub struct AppMe {
    pub user: Named,
    pub phone: Named,
    pub shop: AppShop,
    pub open_shift: Option<AppShift>,
    pub idle_limit_ms: i64,
}

impl AppMe {
    pub async fn load(user: &User, phone: &Phone) -> laravel::Result<Self> {
        let shop = Shop::find_or_fail(phone.shop_id).await?;
        let own = Shift::open_of(user, phone.id).await?;
        let open_shift = match own.or(Shift::open_in(shop.id).await?) {
            Some(shift) => Some(AppShift::load(shift).await?),
            None => None,
        };
        Ok(Self {
            user: user.into(),
            phone: phone.into(),
            shop: shop.into(),
            open_shift,
            idle_limit_ms: IDLE_LIMIT_MS,
        })
    }
}
