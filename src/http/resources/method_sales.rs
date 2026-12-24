use std::collections::HashMap;

use laravel::str::Uuid;
use serde::Serialize;

use super::SaleResource;
use super::later_payments::PaymentInfo;
use crate::models::{PaymentCode, PaymentMethodVersion, Shift, User};
use crate::services::money_taken::Taken;
use crate::support::payment_qr::{self, banks};

/// What a sale's customer was shown to pay to (015 contracts/owner-web.md "Method sales").
#[derive(Clone, Debug, Serialize)]
#[serde(untagged)]
pub enum AccountRef {
    Code {
        /// Its name, or the code of a bank we have none for.
        bank: String,
        end: String,
    },
    Number {
        number: String,
    },
}

impl AccountRef {
    fn new(version: &PaymentMethodVersion, codes: &HashMap<Uuid, PaymentCode>) -> Option<Self> {
        let Some(code) = version.code_id else {
            let number = version.number.clone()?;
            return Some(Self::Number { number });
        };
        let code = codes.get(&code)?;
        let bank = banks::suggested_name(&code.bank_id).unwrap_or(&code.bank_id);
        Some(Self::Code {
            bank: bank.to_owned(),
            end: payment_qr::account_end(&code.account).to_owned(),
        })
    }
}

/// A sale in the list behind a method's total.
#[derive(Clone, Debug, Serialize)]
pub struct MethodSaleResource {
    #[serde(flatten)]
    pub sale: SaleResource,
    /// The payment that took the money, for a sale to be paid later.
    pub taken: Option<PaymentInfo>,
    pub account: Option<AccountRef>,
}

impl MethodSaleResource {
    pub async fn many(
        taken: Vec<Taken>,
        shifts: &[Shift],
        viewer: &User,
        currency: &str,
    ) -> laravel::Result<Vec<Self>> {
        let used = taken.iter().filter_map(Taken::version_id);
        let versions = PaymentMethodVersion::by_ids(used).await?;
        let codes = PaymentCode::of_versions(versions.values()).await?;
        let accounts: Vec<Option<AccountRef>> = taken
            .iter()
            .map(|money| AccountRef::new(versions.get(&money.version_id()?)?, &codes))
            .collect();
        let paid: Vec<_> = taken.iter().map(|t| Some(t.payment.as_ref()?.id)).collect();
        let sales = taken.into_iter().map(|t| t.sale).collect();
        let sales = SaleResource::many(sales, shifts, viewer, currency).await?;
        let rows = sales.into_iter().zip(paid).zip(accounts);
        let row = |((sale, paid), account): ((SaleResource, Option<Uuid>), _)| {
            let taken = sale.payments.iter().find(|p| Some(p.id) == paid).cloned();
            Self {
                sale,
                taken,
                account,
            }
        };
        Ok(rows.map(row).collect())
    }
}
