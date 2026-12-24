//! The shop's payment methods besides cash (015 US6): add one, and change its name, whether it is
//! offered and whether it asks for a reference number. A version is never edited; a change ends it
//! and adds the next, so a sale keeps what it was made with (015 research R5).

use laravel::db;
use laravel::model::{create, update};
use laravel::str::Uuid;
use serde_json::{Value, json};

use super::Refusal;
use crate::models::{
    AuditAction, AuditEntity, AuditEntry, NewAuditEntry, PaymentCode, PaymentMethod,
    PaymentMethodVersion,
};
use crate::services::sales_ledger;

/// Cash is not in the list of methods, and no method may look like it (015 research R4).
const CASH: &str = "Cash";

pub struct NewMethod {
    pub name: String,
    pub asks_reference: bool,
}

/// What an owner changes on a method; `None` keeps the stored value.
#[derive(Default)]
pub struct MethodChanges {
    pub name: Option<String>,
    pub active: Option<bool>,
    pub asks_reference: Option<bool>,
}

pub async fn create(
    actor: Uuid,
    shop: Uuid,
    new: NewMethod,
    now_ms: i64,
) -> laravel::Result<PaymentMethodVersion> {
    let name = new.name.trim();
    db::transaction(async |_| {
        refuse_taken_name(shop, name, None).await?;
        let method = create!(PaymentMethod {
            shop_id: shop,
            created_ms: now_ms,
        })
        .await?;
        let version = create!(PaymentMethodVersion {
            shop_id: shop,
            method_id: method.id,
            name: name.to_owned(),
            active: true,
            asks_reference: new.asks_reference,
            from_ms: now_ms,
            set_by: actor,
        })
        .await?;
        let data = sales_ledger::method_data(&version, None);
        audit(actor, &version, AuditAction::Create, data).await?;
        Ok(version)
    })
    .await
}

/// The method's version from now on: the current one when `changes` changes nothing.
pub async fn update(
    actor: Uuid,
    method: &PaymentMethod,
    changes: MethodChanges,
    now_ms: i64,
) -> laravel::Result<PaymentMethodVersion> {
    db::transaction(async |_| {
        let old = method.current().await?;
        let name = changes.name.as_deref().map_or(&*old.name, str::trim);
        let active = changes.active.unwrap_or(old.active);
        let asks_reference = changes.asks_reference.unwrap_or(old.asks_reference);
        let changed: Vec<&str> = [
            ("name", name != old.name),
            ("active", active != old.active),
            ("asks_reference", asks_reference != old.asks_reference),
        ]
        .into_iter()
        .filter_map(|(field, differs)| differs.then_some(field))
        .collect();
        if changed.is_empty() {
            return Ok(old);
        }
        refuse_taken_name(method.shop_id, name, Some(method.id)).await?;
        // A clock set back must not end a version before it began.
        let from_ms = now_ms.max(old.from_ms);
        end(&old, from_ms).await?;
        let version = create!(PaymentMethodVersion {
            shop_id: old.shop_id,
            method_id: old.method_id,
            name: name.to_owned(),
            active,
            asks_reference,
            code_id: old.code_id,
            full_name: old.full_name.clone(),
            takes_amount: old.takes_amount,
            from_ms,
            set_by: actor,
        })
        .await?;
        let code = PaymentCode::of(&version).await?;
        let mut data = sales_ledger::method_data(&version, code.as_ref());
        data["changed"] = json!(changed);
        audit(actor, &version, AuditAction::Update, data).await?;
        Ok(version)
    })
    .await
}

async fn end(version: &PaymentMethodVersion, at_ms: i64) -> laravel::Result<()> {
    update!(PaymentMethodVersion::query().filter(PaymentMethodVersion::id.eq(version.id)) {
        superseded_ms: Some(at_ms)
    })
    .await?;
    Ok(())
}

/// A name is taken whatever its letter case, also by a method that is off.
async fn refuse_taken_name(shop: Uuid, name: &str, except: Option<Uuid>) -> laravel::Result<()> {
    let wanted = name.to_lowercase();
    let others = PaymentMethodVersion::current(shop).await?.into_iter();
    let taken = others
        .filter(|other| Some(other.method_id) != except)
        .map(|other| other.name)
        .chain([CASH.to_owned()])
        .find(|other| other.to_lowercase() == wanted);
    match taken {
        Some(name) => {
            let said = format!("{name} is already in the list.");
            Err(Refusal::conflict("name_taken", "name", said))
        }
        None => Ok(()),
    }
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
