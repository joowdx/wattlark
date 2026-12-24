use std::collections::{HashMap, HashSet};

use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::str::Uuid;

use crate::models::{PaymentMethod, PaymentMethodVersion, Shop, User};
use crate::support::Money;
use crate::support::payment_qr::{self, CodeKind};

/// The checked content of one account's payment code. Never changed: another code is another row.
#[model]
pub struct PaymentCode {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub method_id: Uuid,
    pub content: String,
    /// This and the next three are read from `content`.
    pub kind: CodeKind,
    pub bank_id: String,
    pub account: String,
    pub account_name: Option<String>,
    pub added_by: Uuid,
    pub added_ms: i64,

    #[belongs_to]
    pub shop: BelongsTo<Shop>,
    #[belongs_to]
    pub method: BelongsTo<PaymentMethod>,
    #[belongs_to(foreign_key = "added_by")]
    pub adder: BelongsTo<User>,
}

impl PaymentCode {
    /// The code `version` shows, if it has one.
    pub async fn of(version: &PaymentMethodVersion) -> laravel::Result<Option<Self>> {
        match version.code_id {
            Some(id) => Self::find(id).await,
            None => Ok(None),
        }
    }

    /// The codes that `versions` show, by their ids.
    pub async fn of_versions(
        versions: impl IntoIterator<Item = &PaymentMethodVersion>,
    ) -> laravel::Result<HashMap<Uuid, Self>> {
        let ids: HashSet<Uuid> = versions.into_iter().filter_map(|v| v.code_id).collect();
        let codes = Self::query().filter(Self::id.is_in(ids)).get().await?;
        Ok(codes.into_iter().map(|c| (c.id, c)).collect())
    }

    /// The text of this code for one payment of `amount`, if it can hold one.
    pub fn with_amount(&self, amount: Money) -> Option<String> {
        let code = payment_qr::PaymentCode::read(&self.content).ok()?;
        code.with_amount(amount)
    }
}

/// A personal code of an account that does not exist.
const MADE_UP: &str = "00020101021127800012com.p2pqrpay0111GXCHPHM2XXX020899964403031821702000000\
    12345670411091700043215204601653036085802PH5908MA*** S.6010Davao City63049628";

#[factory(PaymentCode)]
pub struct PaymentCodeFactory;

impl PaymentCodeFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<PaymentCode> {
        create!(PaymentCode {
            shop: Shop::factory(),
            method: PaymentMethod::factory(),
            content: MADE_UP.to_owned(),
            kind: CodeKind::Personal,
            bank_id: "GXCHPHM2XXX".to_owned(),
            account: "217020000001234567/09170004321".to_owned(),
            account_name: Some("MA*** S.".to_owned()),
            adder: User::factory(),
            added_ms: crate::support::now_ms(),
        })
    }
}
