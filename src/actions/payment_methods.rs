//! The shop's payment methods besides cash (015 US1, US5 and US6): add one, with a payment
//! code or with the number of its account, and change its name, whether it is offered, whether it
//! asks for a reference number, the number, and the account's full name. One that no payment was
//! received with can be deleted (US9).

use laravel::http::StatusCode;
use laravel::model::create;
use laravel::str::Uuid;

use super::Refusal;
use super::method_versions::{self, Setting, Settings};
use super::payment_codes::{self, NewCode};
use crate::models::{PaymentCode, PaymentMethod, PaymentMethodVersion};
use crate::services::method_use;
use crate::support::{account_number, transaction};

/// Cash is not in the list of methods, and no method may look like it (015 research R4).
const CASH: &str = "Cash";

const BAD_NUMBER: &str = "Use 4 to 30 digits, at most 60 characters in all. Spaces, hyphens and a \
                          + in front are fine.";

pub struct NewMethod {
    pub name: String,
    pub asks_reference: bool,
    /// Only without a code, and then always.
    pub number: Option<String>,
    pub code: Option<NewCode>,
}

/// What an owner changes on a method; `None` keeps the stored value.
#[derive(Default)]
pub struct MethodChanges {
    pub name: Option<String>,
    pub active: Option<bool>,
    pub asks_reference: Option<bool>,
    pub number: Option<String>,
    /// An empty one takes the stored one away.
    pub full_name: Option<String>,
}

pub async fn create(
    actor: Uuid,
    shop: Uuid,
    new: NewMethod,
    now_ms: i64,
) -> laravel::Result<PaymentMethodVersion> {
    let name = new.name.trim();
    transaction::write(async || {
        refuse_taken_name(shop, name, None).await?;
        let number = number_for(new.code.is_some(), new.number.as_deref())?;
        let method = create!(PaymentMethod {
            shop_id: shop,
            created_ms: now_ms,
        })
        .await?;
        let by = Setting {
            actor,
            shop,
            method: method.id,
            from_ms: now_ms,
        };
        let (code_id, full_name) = match &new.code {
            Some(code) => {
                let stored = payment_codes::store(by, code).await?;
                (Some(stored.id), code.full_name.clone())
            }
            None => (None, None),
        };
        let settings = Settings {
            name: name.to_owned(),
            active: true,
            asks_reference: new.asks_reference,
            code_id,
            number,
            full_name,
            takes_amount: None,
        };
        method_versions::first(by, settings).await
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
    transaction::write(async || {
        let old = method.current().await?;
        let mut settings = Settings::from(&old);
        if let Some(name) = &changes.name {
            settings.name = name.trim().to_owned();
            refuse_taken_name(method.shop_id, &settings.name, Some(method.id)).await?;
        }
        if let Some(number) = &changes.number {
            settings.number = number_for(old.code_id.is_some(), Some(number))?;
        }
        if let Some(full_name) = &changes.full_name {
            let code = PaymentCode::of(&old).await?;
            settings.full_name = full_name_for(code.as_ref(), full_name)?;
        }
        settings.active = changes.active.unwrap_or(settings.active);
        settings.asks_reference = changes.asks_reference.unwrap_or(settings.asks_reference);
        method_versions::next(actor, old, settings, now_ms).await
    })
    .await
}

/// Takes `method` out of every list, unless a payment was received with it (015 research R16, R17).
pub async fn delete(
    actor: Uuid,
    method: &PaymentMethod,
    now_ms: i64,
) -> laravel::Result<PaymentMethodVersion> {
    transaction::write(async || {
        let last = method.current().await?;
        if method_use::used(method.shop_id).await?.contains(&method.id) {
            let name = &last.name;
            let said =
                format!("{name} has been used, so it cannot be deleted. Turn it off instead.");
            return Err(Refusal::conflict("method_used", "payment_method", said));
        }
        method_versions::end(actor, last, now_ms).await
    })
    .await
}

/// The number to store for a method that has a code or not.
fn number_for(has_code: bool, typed: Option<&str>) -> laravel::Result<Option<String>> {
    let typed = typed.map(str::trim).unwrap_or_default();
    if has_code && typed.is_empty() {
        return Ok(None);
    }
    if has_code {
        let said = "Only a method without a payment code has a number.";
        return Err(Refusal::invalid("number", said));
    }
    match account_number(typed) {
        Some(number) => Ok(Some(number.to_owned())),
        None => Err(Refusal::error(
            StatusCode::BAD_REQUEST,
            "bad_number",
            Some("number"),
            BAD_NUMBER,
        )),
    }
}

/// The full name to store for the account of `code`.
fn full_name_for(code: Option<&PaymentCode>, typed: &str) -> laravel::Result<Option<String>> {
    let full_name = payment_codes::typed_name(typed);
    match code {
        Some(code) => {
            payment_codes::refuse_nameless(code.account_name.as_deref(), full_name.as_deref())?;
        }
        None if full_name.is_some() => {
            let said = "Only a method with a payment code has a full name.";
            return Err(Refusal::invalid("full_name", said));
        }
        None => {}
    }
    Ok(full_name)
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
