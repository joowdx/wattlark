use std::collections::{HashMap, HashSet};

use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::str::Uuid;

use crate::models::{PaymentCode, PaymentMethod, Sale, ServerRun, Shop, User};
use crate::support::{Money, payment_qr};

/// A payment method from `from_ms` until the next version replaced it or the method was deleted. A
/// sale names the version it was made with, so a later change never rewrites it (015 research R3).
#[model]
pub struct PaymentMethodVersion {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub method_id: Uuid,
    pub name: String,
    pub active: bool,
    pub asks_reference: bool,
    pub code_id: Option<Uuid>,
    /// The account's number as the owner typed it; None exactly when there is a code.
    pub number: Option<String>,
    /// The account's full name as the owner typed it.
    pub full_name: Option<String>,
    /// Whether apps take an amount in the code; None until the owner tried it.
    pub takes_amount: Option<bool>,
    pub from_ms: i64,
    pub set_by: Uuid,
    /// None for the current one. A method without one is deleted.
    pub superseded_ms: Option<i64>,

    #[belongs_to]
    pub shop: BelongsTo<Shop>,
    #[belongs_to]
    pub method: BelongsTo<PaymentMethod>,
    #[belongs_to(foreign_key = "set_by")]
    pub setter: BelongsTo<User>,
}

impl PaymentMethodVersion {
    /// What `shop` offers besides cash: its methods that are on, by name.
    pub async fn on_offer(shop: Uuid) -> laravel::Result<Vec<Self>> {
        let mut versions = Self::current(shop).await?;
        versions.retain(|v| v.active);
        Ok(versions)
    }

    /// Every method of `shop` as it is now, by name, those that are off last.
    pub async fn current(shop: Uuid) -> laravel::Result<Vec<Self>> {
        let mut versions = Self::query()
            .filter(Self::shop_id.eq(shop))
            .filter(Self::superseded_ms.is_null())
            .get()
            .await?;
        versions.sort_by_cached_key(|v| (!v.active, v.name.to_lowercase(), v.id));
        Ok(versions)
    }

    /// Rises with every change of a method of `shop`: a change adds a version, and deleting ends one
    /// (015 research R7). It counts on from the server's start, as a rebuild carries over fewer
    /// versions and no tablet may meet a number again.
    pub async fn revision(shop: Uuid) -> laravel::Result<i64> {
        let versions = || Self::query().filter(Self::shop_id.eq(shop));
        let ended = versions().filter(Self::superseded_ms.is_not_null());
        let changes = i64::try_from(versions().count().await? + ended.count().await?)?;
        Ok(ServerRun::latest_start().await?.unwrap_or(0) + changes)
    }

    pub fn was_current(&self, at_ms: i64) -> bool {
        self.from_ms <= at_ms && self.superseded_ms.is_none_or(|end| at_ms < end)
    }

    /// The same to a customer: only its name, its code or number and whether it is on are shown to
    /// them.
    pub fn shows_the_same_as(&self, other: &Self) -> bool {
        let shown = |v: &Self| (v.name.clone(), v.code_id, v.number.clone(), v.active);
        shown(self) == shown(other)
    }

    /// The account its customers pay to: the number, or that of `code`, this version's.
    pub fn account<'a>(&'a self, code: Option<&'a PaymentCode>) -> Option<&'a str> {
        let of_code = code.map(|code| payment_qr::account_number(&code.account));
        self.number.as_deref().or(of_code)
    }

    /// What a customer who owes `total` scans: `code`, this version's, with the total in it once the
    /// owner saw that apps take one (015 FR-019).
    pub fn text_for(&self, code: &PaymentCode, total: Option<Money>) -> Option<String> {
        match total {
            Some(total) if self.takes_amount == Some(true) => code.with_amount(total),
            _ => Some(code.content.clone()),
        }
    }

    /// Since when the owner's last answer about the amount holds, for each of `versions` with one.
    pub async fn tried_ms(versions: &[Self]) -> laravel::Result<HashMap<Uuid, i64>> {
        let tried: Vec<&Self> = versions
            .iter()
            .filter(|v| v.takes_amount.is_some())
            .collect();
        let codes: Vec<Uuid> = tried.iter().filter_map(|v| v.code_id).collect();
        let query = Self::query().filter(Self::code_id.is_in(codes));
        let mut all = query.get().await?;
        all.sort_by_key(|v| std::cmp::Reverse((v.from_ms, v.id)));
        let since = |now: &Self| {
            all.iter()
                .filter(|v| v.method_id == now.method_id)
                .take_while(|v| (v.code_id, v.takes_amount) == (now.code_id, now.takes_amount))
                .last()
                .map(|v| (now.id, v.from_ms))
        };
        Ok(tried.into_iter().filter_map(since).collect())
    }

    /// The versions that `sales` were made with, by their ids.
    pub async fn of_sales(
        sales: impl IntoIterator<Item = &Sale>,
    ) -> laravel::Result<HashMap<Uuid, Self>> {
        Self::by_ids(sales.into_iter().filter_map(|s| s.payment_version_id)).await
    }

    pub async fn by_ids(
        ids: impl IntoIterator<Item = Uuid>,
    ) -> laravel::Result<HashMap<Uuid, Self>> {
        let ids: HashSet<Uuid> = ids.into_iter().collect();
        let versions = Self::query().filter(Self::id.is_in(ids)).get().await?;
        Ok(versions.into_iter().map(|v| (v.id, v)).collect())
    }
}

#[factory(PaymentMethodVersion)]
pub struct PaymentMethodVersionFactory;

impl PaymentMethodVersionFactory {
    /// Made up, and always the same.
    pub const NUMBER: &str = "0917 555 0123";

    fn definition(fake: &mut Faker) -> impl IntoCreate<PaymentMethodVersion> {
        create!(PaymentMethodVersion {
            shop: Shop::factory(),
            method: PaymentMethod::factory(),
            name: format!("Method {}", fake.unique().number(1..1_000_000)),
            active: true,
            asks_reference: true,
            number: Some(Self::NUMBER.to_owned()),
            from_ms: crate::support::now_ms(),
            setter: User::factory(),
        })
    }

    pub fn named(self, name: &str) -> Self {
        let name = name.to_owned();
        self.state(move |version, _| version.name(&name))
    }

    pub fn off(self) -> Self {
        self.state(|version, _| version.active(false))
    }

    pub fn without_reference(self) -> Self {
        self.state(|version, _| version.asks_reference(false))
    }

    /// With `code`, a code of the same method.
    pub fn code(self, code: &PaymentCode) -> Self {
        let id = code.id;
        self.state(move |version, _| version.code_id(Some(id)).number(None::<String>))
    }
}
