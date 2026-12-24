//! The versions of a payment method (015 research R3). A version is never edited: a change ends it
//! and adds the next, so a sale keeps what it was made with. Deleting a method ends its last version
//! and adds none (R16). Every version, and that end, is in the history.

use laravel::model::{create, update};
use laravel::str::Uuid;
use serde_json::{Value, json};

use crate::models::{
    AuditAction, AuditEntity, AuditEntry, NewAuditEntry, PaymentCode, PaymentMethodVersion,
};
use crate::services::sales_ledger;
use crate::support::transaction;

/// What the owner set on a method.
#[derive(Clone)]
pub struct Settings {
    pub name: String,
    pub active: bool,
    pub asks_reference: bool,
    pub code_id: Option<Uuid>,
    /// None exactly when there is a code.
    pub number: Option<String>,
    pub full_name: Option<String>,
    pub takes_amount: Option<bool>,
}

impl From<&PaymentMethodVersion> for Settings {
    fn from(version: &PaymentMethodVersion) -> Self {
        Self {
            name: version.name.clone(),
            active: version.active,
            asks_reference: version.asks_reference,
            code_id: version.code_id,
            number: version.number.clone(),
            full_name: version.full_name.clone(),
            takes_amount: version.takes_amount,
        }
    }
}

impl Settings {
    fn changed_from(&self, old: &Self) -> Vec<&'static str> {
        [
            ("name", self.name != old.name),
            ("active", self.active != old.active),
            ("asks_reference", self.asks_reference != old.asks_reference),
            ("code_id", self.code_id != old.code_id),
            ("number", self.number != old.number),
            ("full_name", self.full_name != old.full_name),
            ("takes_amount", self.takes_amount != old.takes_amount),
        ]
        .into_iter()
        .filter_map(|(field, differs)| differs.then_some(field))
        .collect()
    }
}

/// Who sets a method of which shop, from when.
#[derive(Clone, Copy)]
pub struct Setting {
    pub actor: Uuid,
    pub shop: Uuid,
    pub method: Uuid,
    pub from_ms: i64,
}

pub async fn first(by: Setting, settings: Settings) -> laravel::Result<PaymentMethodVersion> {
    transaction::write(async || {
        let version = add(by, settings).await?;
        let data = data(&version).await?;
        audit(by.actor, &version, AuditAction::Create, data).await?;
        Ok(version)
    })
    .await
}

/// The version after `old`, or `old` itself when `settings` changes nothing.
pub async fn next(
    actor: Uuid,
    old: PaymentMethodVersion,
    settings: Settings,
    now_ms: i64,
) -> laravel::Result<PaymentMethodVersion> {
    let changed = settings.changed_from(&Settings::from(&old));
    if changed.is_empty() {
        return Ok(old);
    }
    let by = Setting {
        actor,
        shop: old.shop_id,
        method: old.method_id,
        // Later than the old one also when the clock was set back: the times tell which came last.
        from_ms: now_ms.max(old.from_ms + 1),
    };
    transaction::write(async || {
        supersede(&old, by.from_ms).await?;
        let version = add(by, settings).await?;
        let mut data = data(&version).await?;
        data["changed"] = json!(changed);
        audit(actor, &version, AuditAction::Update, data).await?;
        Ok(version)
    })
    .await
}

/// Ends `last` with no version after it, which deletes its method.
pub async fn end(
    actor: Uuid,
    mut last: PaymentMethodVersion,
    now_ms: i64,
) -> laravel::Result<PaymentMethodVersion> {
    let end_ms = now_ms.max(last.from_ms);
    last.superseded_ms = Some(end_ms);
    transaction::write(async || {
        supersede(&last, end_ms).await?;
        let code = PaymentCode::of(&last).await?;
        let data = sales_ledger::method_end_data(&last, code.as_ref());
        audit(actor, &last, AuditAction::Delete, data).await
    })
    .await?;
    Ok(last)
}

async fn supersede(version: &PaymentMethodVersion, end_ms: i64) -> laravel::Result<()> {
    update!(PaymentMethodVersion::query().filter(PaymentMethodVersion::id.eq(version.id)) {
        superseded_ms: Some(end_ms)
    })
    .await?;
    Ok(())
}

async fn add(by: Setting, settings: Settings) -> laravel::Result<PaymentMethodVersion> {
    create!(PaymentMethodVersion {
        shop_id: by.shop,
        method_id: by.method,
        name: settings.name,
        active: settings.active,
        asks_reference: settings.asks_reference,
        code_id: settings.code_id,
        number: settings.number,
        full_name: settings.full_name,
        takes_amount: settings.takes_amount,
        from_ms: by.from_ms,
        set_by: by.actor,
    })
    .await
}

async fn data(version: &PaymentMethodVersion) -> laravel::Result<Value> {
    let code = PaymentCode::of(version).await?;
    Ok(sales_ledger::method_data(version, code.as_ref()))
}

async fn audit(
    actor: Uuid,
    version: &PaymentMethodVersion,
    action: AuditAction,
    data: Value,
) -> laravel::Result<()> {
    AuditEntry::append(NewAuditEntry {
        actor: Some(actor),
        shop: Some(version.shop_id),
        entity: AuditEntity::PaymentMethod,
        entity_id: version.method_id,
        action,
        data,
    })
    .await?;
    Ok(())
}
