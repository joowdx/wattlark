//! "Made with old details" (015 research R6): a sale is stored with the method as the seller's screen
//! showed it, also when the owner had changed the method by then. Worked out when it is read.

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

    /// Whether a sale made at `at_ms` showed details in `used` that a later version had replaced.
    pub fn were_old(&self, used: &PaymentMethodVersion, at_ms: i64) -> bool {
        let versions = self.0.get(&used.method_id).into_iter().flatten();
        let mut later = versions.filter(|v| v.from_ms >= used.from_ms && v.id != used.id);
        later.any(|v| v.was_current(at_ms) && !v.shows_the_same_as(used))
    }
}
