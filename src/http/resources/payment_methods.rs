//! Payment methods and what they took, for the web and for the app (015 contracts).

use laravel::str::Uuid;
use serde::Serialize;

use super::MoneyResource;
use crate::actions::payment_codes::Reading;
use crate::models::{PaymentCode, PaymentMethodVersion, ShiftMethodTotal, Shop};
use crate::services::method_totals::MethodTotals;
use crate::services::method_use;
use crate::support::payment_qr::{CodeKind, account_end, banks};
use crate::support::{Money, transaction};

/// A method in the owner's list.
#[derive(Debug, Serialize)]
pub struct PaymentMethodRow {
    pub id: Uuid,
    pub name: String,
    pub active: bool,
    pub asks_reference: bool,
    /// None exactly when there is a code.
    pub number: Option<String>,
    /// No payment was received with it.
    pub can_delete: bool,
    pub code: Option<MethodCode>,
}

/// The account a method's code pays into, enough for its owner to know it.
#[derive(Debug, Serialize)]
pub struct MethodCode {
    pub id: Uuid,
    pub kind: CodeKind,
    pub bank: BankRef,
    pub account_name: Option<String>,
    pub account_end: String,
    pub full_name: Option<String>,
    /// None until the owner tried it.
    pub takes_amount: Option<bool>,
    /// Since when `takes_amount` is known.
    pub tried_ms: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct BankRef {
    pub id: String,
    /// None for a bank the table does not know.
    pub name: Option<&'static str>,
}

impl BankRef {
    fn new(id: &str) -> Self {
        Self {
            id: id.to_owned(),
            name: banks::suggested_name(id),
        }
    }
}

/// What the picture of a code says, for the owner to confirm.
#[derive(Debug, Serialize)]
pub struct CodeReading {
    pub content: String,
    pub kind: CodeKind,
    pub bank: BankRef,
    pub account_end: String,
    pub account_name: Option<String>,
    pub other_account: bool,
}

impl From<&Reading> for CodeReading {
    fn from(reading: &Reading) -> Self {
        let code = &reading.code;
        Self {
            content: code.content().to_owned(),
            kind: code.kind(),
            bank: BankRef::new(code.bank_id()),
            account_end: code.account_end().to_owned(),
            account_name: code.account_name().map(str::to_owned),
            other_account: reading.other_account,
        }
    }
}

impl PaymentMethodRow {
    pub async fn for_shop(shop: &Shop) -> laravel::Result<Vec<Self>> {
        let versions = PaymentMethodVersion::current(shop.id).await?;
        let mut codes = PaymentCode::of_versions(&versions).await?;
        let tried = PaymentMethodVersion::tried_ms(&versions).await?;
        let used = method_use::used(shop.id).await?;
        let rows = versions.into_iter().map(|v| Self {
            id: v.method_id,
            active: v.active,
            asks_reference: v.asks_reference,
            number: v.number,
            can_delete: !used.contains(&v.method_id),
            code: v
                .code_id
                .and_then(|id| codes.remove(&id))
                .map(|code| MethodCode {
                    id: code.id,
                    kind: code.kind,
                    bank: BankRef::new(&code.bank_id),
                    account_name: code.account_name,
                    account_end: account_end(&code.account).to_owned(),
                    full_name: v.full_name,
                    takes_amount: v.takes_amount,
                    tried_ms: tried.get(&v.id).copied(),
                }),
            name: v.name,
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
    /// The account its customers pay to, to compare a receipt with.
    pub account: Option<String>,
    /// Shown exactly as sent; missing when there is a code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<AppPaymentCode>,
}

/// The method's payment code and the names to check it by.
#[derive(Debug, Serialize)]
pub struct AppPaymentCode {
    pub content: String,
    pub kind: CodeKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub full_name: Option<String>,
    /// The owner tried it with an amount in it and it worked.
    pub takes_amount: bool,
}

impl AppPaymentMethods {
    /// The methods and their revision as they are at one moment, so that no change is missed.
    pub async fn load(shop: &Shop) -> laravel::Result<Self> {
        transaction::read(async || Self::now(shop).await).await
    }

    async fn now(shop: &Shop) -> laravel::Result<Self> {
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
            account: version.account(code.as_ref()).map(str::to_owned),
            name: version.name,
            asks_reference: version.asks_reference,
            number: version.number,
            code: code.map(|code| AppPaymentCode {
                content: code.content,
                kind: code.kind,
                account_name: code.account_name,
                full_name: version.full_name,
                takes_amount: version.takes_amount == Some(true),
            }),
        }
    }
}
