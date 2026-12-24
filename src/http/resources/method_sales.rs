use serde::Serialize;

use super::SaleResource;
use crate::models::{PaymentCode, PaymentMethodVersion, Shift, User};
use crate::services::money_taken::Taken;
use crate::support::payment_qr::{self, banks};

/// The account a sale's customer was shown (015 contracts/owner-web.md "Method sales").
#[derive(Clone, Debug, Serialize)]
pub struct AccountRef {
    /// Its name, or the code of a bank we have none for.
    pub bank: String,
    pub end: String,
}

impl From<&PaymentCode> for AccountRef {
    fn from(code: &PaymentCode) -> Self {
        let bank = banks::suggested_name(&code.bank_id).unwrap_or(&code.bank_id);
        Self {
            bank: bank.to_owned(),
            end: payment_qr::account_end(&code.account).to_owned(),
        }
    }
}

/// A sale in the list behind a method's total.
#[derive(Clone, Debug, Serialize)]
pub struct MethodSaleResource {
    #[serde(flatten)]
    pub sale: SaleResource,
    /// None when the method had no payment code.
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
            .map(|money| {
                let code = versions.get(&money.version_id()?)?.code_id?;
                codes.get(&code).map(AccountRef::from)
            })
            .collect();
        let sales = taken.into_iter().map(|t| t.sale).collect();
        let sales = SaleResource::many(sales, shifts, viewer, currency).await?;
        let rows = sales.into_iter().zip(accounts);
        Ok(rows.map(|(sale, account)| Self { sale, account }).collect())
    }
}
