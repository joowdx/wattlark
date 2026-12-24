//! "Made with old details" (015 research R6): a sale is stored with the method as the seller's screen
//! showed it, also when the owner had changed the method by then. "Made with a deleted method" takes
//! its place once the method is deleted (R16). Both are worked out when a sale is read.

use std::collections::{HashMap, HashSet};

use laravel::str::Uuid;

use crate::models::PaymentMethodVersion;

/// Every version of some methods, by method.
pub struct MethodHistory(HashMap<Uuid, Vec<PaymentMethodVersion>>);

impl MethodHistory {
    /// Of the methods that `versions` belong to.
    pub async fn of(
        versions: impl IntoIterator<Item = &PaymentMethodVersion>,
    ) -> laravel::Result<Self> {
        let methods: HashSet<Uuid> = versions.into_iter().map(|v| v.method_id).collect();
        let all = PaymentMethodVersion::query()
            .filter(PaymentMethodVersion::method_id.is_in(methods))
            .get()
            .await?;
        let mut by_method: HashMap<Uuid, Vec<PaymentMethodVersion>> = HashMap::new();
        for version in all {
            by_method
                .entry(version.method_id)
                .or_default()
                .push(version);
        }
        Ok(Self(by_method))
    }

    /// Whether the method of `used` is deleted. It had no sale then, so each one it has came later.
    pub fn is_deleted(&self, used: &PaymentMethodVersion) -> bool {
        self.versions(used).all(|v| v.superseded_ms.is_some())
    }

    /// Whether a sale made at `at_ms` showed details in `used` that a later version had replaced.
    /// Never of a deleted method.
    pub fn were_old(&self, used: &PaymentMethodVersion, at_ms: i64) -> bool {
        if self.is_deleted(used) {
            return false;
        }
        let mut later = self
            .versions(used)
            .filter(|v| v.from_ms >= used.from_ms && v.id != used.id);
        later.any(|v| v.was_current(at_ms) && !v.shows_the_same_as(used))
    }

    fn versions(&self, used: &PaymentMethodVersion) -> impl Iterator<Item = &PaymentMethodVersion> {
        self.0.get(&used.method_id).into_iter().flatten()
    }
}
