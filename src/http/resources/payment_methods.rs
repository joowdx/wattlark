//! Payment methods and what they took, for the web and for the app (015 contracts).

use laravel::str::Uuid;
use serde::Serialize;

use super::MoneyResource;
use crate::models::{PaymentCode, PaymentMethodVersion, ShiftMethodTotal, Shop};
use crate::services::method_totals::MethodTotals;
use crate::support::Money;

/// A method in the owner's list.
#[derive(Debug, Serialize)]
pub struct PaymentMethodRow {
    pub id: Uuid,
    pub name: String,
    pub active: bool,
    pub asks_reference: bool,
}

impl PaymentMethodRow {
    pub async fn for_shop(shop: &Shop) -> laravel::Result<Vec<Self>> {
        let versions = PaymentMethodVersion::current(shop.id).await?.into_iter();
        let rows = versions.map(|v| Self {
            id: v.method_id,
            name: v.name,
            active: v.active,
            asks_reference: v.asks_reference,
        });
        Ok(rows.collect())
    }
}

/// The method of a sale, under the name it had then.
#[derive(Clone, Debug, Serialize)]
pub struct MethodRef {
    pub id: Uuid,
    pub name: String,
}

impl From<&PaymentMethodVersion> for MethodRef {
    fn from(version: &PaymentMethodVersion) -> Self {
        Self {
            id: version.method_id,
            name: version.name.clone(),
        }
    }
}

/// What one method took, on the web.
#[derive(Clone, Debug, Serialize)]
pub struct MethodTotalResource {
    pub id: Uuid,
    pub name: String,
    pub total: MoneyResource,
}

impl MethodTotalResource {
    pub fn many(totals: &MethodTotals, currency: &str) -> Vec<Self> {
        let totals = totals.by_name().into_iter().map(|t| Self {
            id: t.method_id,
            name: t.name.clone(),
            total: MoneyResource::new(Money(t.total_minor), currency),
        });
        totals.collect()
    }

    /// As stored when the shift closed.
    pub fn stored(totals: &[ShiftMethodTotal], currency: &str) -> Vec<Self> {
        let totals = totals.iter().map(|t| Self {
            id: t.method_id,
            name: t.name.clone(),
            total: MoneyResource::new(Money(t.total_minor), currency),
        });
        totals.collect()
    }
}

/// What one method took, in the app.
#[derive(Clone, Debug, Serialize)]
pub struct AppMethodTotal {
    pub id: Uuid,
    pub name: String,
    pub total_minor: i64,
}

impl From<ShiftMethodTotal> for AppMethodTotal {
    fn from(total: ShiftMethodTotal) -> Self {
        Self {
            id: total.method_id,
            name: total.name,
            total_minor: total.total_minor,
        }
    }
}

/// `GET /payment-methods`: what the tablet offers besides cash.
#[derive(Debug, Serialize)]
pub struct AppPaymentMethods {
    /// Rises with every change to the shop's methods (015 research R7).
    pub revision: i64,
    pub methods: Vec<AppPaymentMethod>,
}

#[derive(Debug, Serialize)]
pub struct AppPaymentMethod {
    pub id: Uuid,
    pub version_id: Uuid,
    pub name: String,
    pub asks_reference: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<AppPaymentCode>,
}

/// The method's payment code and the names to check it by.
#[derive(Debug, Serialize)]
pub struct AppPaymentCode {
    pub content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub full_name: Option<String>,
    /// The owner tried it with an amount in it and it worked.
    pub takes_amount: bool,
}

impl AppPaymentMethods {
    pub async fn load(shop: &Shop) -> laravel::Result<Self> {
        let versions = PaymentMethodVersion::on_offer(shop.id).await?;
        let shown = versions.iter().filter_map(|v| v.code_id);
        let mut codes = PaymentCode::query()
            .filter(PaymentCode::id.is_in(shown.collect::<Vec<_>>()))
            .get()
            .await?;
        let methods = versions
            .into_iter()
            .map(|version| {
                let at = codes.iter().position(|c| Some(c.id) == version.code_id);
                AppPaymentMethod::new(version, at.map(|at| codes.swap_remove(at)))
            })
            .collect();
        Ok(Self {
            revision: PaymentMethodVersion::revision(shop.id).await?,
            methods,
        })
    }
}

impl AppPaymentMethod {
    fn new(version: PaymentMethodVersion, code: Option<PaymentCode>) -> Self {
        Self {
            id: version.method_id,
            version_id: version.id,
            name: version.name,
            asks_reference: version.asks_reference,
            code: code.map(|code| AppPaymentCode {
                content: code.content,
                account_name: code.account_name,
                full_name: version.full_name,
                takes_amount: version.takes_amount == Some(true),
            }),
        }
    }
}
