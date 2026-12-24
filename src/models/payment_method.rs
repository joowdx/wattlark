//! A way of paying other than cash (015 data-model.md). Its row never changes: what it is called,
//! whether it is on and its code are in its versions. One without a current version is deleted.

use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::str::Uuid;

use crate::models::{PaymentMethodVersion, Shop, User};

#[model]
pub struct PaymentMethod {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub created_ms: i64,

    #[belongs_to]
    pub shop: BelongsTo<Shop>,
}

impl PaymentMethod {
    /// What the method is now; 404 when it is deleted.
    pub async fn current(&self) -> laravel::Result<PaymentMethodVersion> {
        PaymentMethodVersion::query()
            .filter(PaymentMethodVersion::method_id.eq(self.id))
            .filter(PaymentMethodVersion::superseded_ms.is_null())
            .first_or_fail()
            .await
    }

    /// What the method is now, or was when it was deleted.
    pub async fn last(&self) -> laravel::Result<PaymentMethodVersion> {
        PaymentMethodVersion::query()
            .filter(PaymentMethodVersion::method_id.eq(self.id))
            .order_by(PaymentMethodVersion::from_ms.desc())
            .order_by(PaymentMethodVersion::id.desc())
            .first_or_fail()
            .await
    }

    /// Its version `id`, also one that was replaced; None when that is another method's.
    pub async fn version(&self, id: Uuid) -> laravel::Result<Option<PaymentMethodVersion>> {
        PaymentMethodVersion::query()
            .filter(PaymentMethodVersion::method_id.eq(self.id))
            .filter(PaymentMethodVersion::id.eq(id))
            .first()
            .await
    }
}

#[factory(PaymentMethod)]
pub struct PaymentMethodFactory;

impl PaymentMethodFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<PaymentMethod> {
        create!(PaymentMethod {
            shop: Shop::factory(),
            created_ms: crate::support::now_ms(),
        })
    }
}

/// Only the owner sees and changes the methods of a shop.
pub struct PaymentMethodPolicy;

#[policy]
impl PaymentMethodPolicy {
    pub fn manage(user: &User) -> bool {
        user.is_owner()
    }
}
