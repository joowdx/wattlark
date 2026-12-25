//! The payment code of a method (015 US1 and US5): read it from a picture, which stores nothing,
//! and give a method the code the owner confirmed. The content is read again then, and everything
//! known about the account comes from it.

use laravel::http::StatusCode;
use laravel::model::create;
use laravel::str::Uuid;

use super::Refusal;
use super::method_versions::{self, Setting, Settings};
use crate::models::{self, PaymentMethod, PaymentMethodVersion};
use crate::support::{
    payment_qr::{CodeRefusal, PaymentCode, picture},
    transaction,
};

/// What the owner confirmed.
pub struct NewCode {
    pub content: String,
    pub full_name: Option<String>,
}

impl NewCode {
    pub fn new(content: String, full_name: Option<&str>) -> Self {
        Self {
            content,
            full_name: full_name.and_then(typed_name),
        }
    }
}

/// What a picture of a code says.
pub struct Reading {
    pub code: PaymentCode,
    /// It names another account than the one the method has now.
    pub other_account: bool,
}

/// Reads `file`, a picture of a code for `method`, or for a new one.
pub async fn read(shop: Uuid, method: Option<Uuid>, file: Vec<u8>) -> laravel::Result<Reading> {
    // A large picture takes a while, which must not hold up the readings of the meters.
    let found = tokio::task::spawn_blocking(move || picture::read(&file)).await?;
    let code = found
        .and_then(|content| PaymentCode::read(&content))
        .map_err(|refusal| refused(refusal, "picture"))?;
    refuse_taken_account(shop, method, &code, "picture").await?;
    let old = match method {
        Some(method) => code_now(shop, method).await?,
        None => None,
    };
    let other_account = old.is_some_and(|old| !same_account(&old, &code));
    Ok(Reading {
        code,
        other_account,
    })
}

/// Gives `method` the code `new`, its first or another one. Whether apps take an amount in it is
/// not known until the owner tries it.
pub async fn replace(
    actor: Uuid,
    method: &PaymentMethod,
    new: &NewCode,
    other_account: bool,
    now_ms: i64,
) -> laravel::Result<PaymentMethodVersion> {
    transaction::write(async || {
        let version = method.current().await?;
        let mut settings = Settings::from(&version);
        let old = models::PaymentCode::of(&version).await?;
        let code = checked(new)?;
        let another = old.as_ref().is_some_and(|old| !same_account(old, &code));
        if another && !other_account {
            let said = "This code belongs to another account. Confirm the change.";
            return Err(Refusal::conflict("other_account", "content", said));
        }
        if old.is_none_or(|old| old.content != new.content) {
            let by = Setting {
                actor,
                shop: method.shop_id,
                method: method.id,
                from_ms: now_ms,
            };
            settings.code_id = Some(store(by, new).await?.id);
            settings.number = None;
            settings.takes_amount = None;
        }
        settings.full_name.clone_from(&new.full_name);
        method_versions::next(actor, version, settings, now_ms).await
    })
    .await
}

/// Stores `new` as a code of the method, after every check a picture of it passes.
pub(super) async fn store(by: Setting, new: &NewCode) -> laravel::Result<models::PaymentCode> {
    let code = checked(new)?;
    refuse_taken_account(by.shop, Some(by.method), &code, "content").await?;
    create!(models::PaymentCode {
        shop_id: by.shop,
        method_id: by.method,
        content: code.content().to_owned(),
        kind: code.kind(),
        bank_id: code.bank_id().to_owned(),
        account: code.account().to_owned(),
        account_name: code.account_name().map(str::to_owned),
        added_by: by.actor,
        added_ms: by.from_ms,
    })
    .await
}

/// A name as typed, without the spaces around it; None when nothing was.
pub(super) fn typed_name(typed: &str) -> Option<String> {
    Some(typed.trim().to_owned()).filter(|name| !name.is_empty())
}

/// The customer checks the account by its name, so the code or the owner has to give one.
pub(super) fn refuse_nameless(in_code: Option<&str>, typed: Option<&str>) -> laravel::Result<()> {
    if in_code.or(typed).is_some() {
        return Ok(());
    }
    let said = "This code has no name in it. Type the account's full name.";
    Err(Refusal::invalid("full_name", said))
}

fn checked(new: &NewCode) -> laravel::Result<PaymentCode> {
    let code = PaymentCode::read(&new.content).map_err(|refusal| refused(refusal, "content"))?;
    refuse_nameless(code.account_name(), new.full_name.as_deref())?;
    Ok(code)
}

async fn code_now(shop: Uuid, method: Uuid) -> laravel::Result<Option<models::PaymentCode>> {
    let versions = PaymentMethodVersion::current(shop).await?;
    match versions.iter().find(|version| version.method_id == method) {
        Some(version) => models::PaymentCode::of(version).await,
        None => Ok(None),
    }
}

fn same_account(stored: &models::PaymentCode, code: &PaymentCode) -> bool {
    stored.bank_id == code.bank_id() && stored.account == code.account()
}

/// An account belongs to one method of the shop, on or off, or a sale could not say which.
async fn refuse_taken_account(
    shop: Uuid,
    except: Option<Uuid>,
    code: &PaymentCode,
    field: &'static str,
) -> laravel::Result<()> {
    let mut others = PaymentMethodVersion::current(shop).await?;
    others.retain(|version| Some(version.method_id) != except);
    let codes = models::PaymentCode::of_versions(&others).await?;
    let taken = others.iter().find(|version| {
        let stored = version.code_id.and_then(|id| codes.get(&id));
        stored.is_some_and(|stored| same_account(stored, code))
    });
    match taken {
        Some(version) => {
            let said = format!("This account is already used by {}.", version.name);
            Err(Refusal::conflict("account_taken", field, said))
        }
        None => Ok(()),
    }
}

/// `refusal` in the owner's words (015 contracts/owner-web.md).
fn refused(refusal: CodeRefusal, field: &'static str) -> laravel::Error {
    let (code, said) = match refusal {
        CodeRefusal::BadPicture => (
            "bad_picture",
            "Use a PNG, JPEG or WebP picture of at most 8 MB.",
        ),
        CodeRefusal::Unreadable => ("unreadable", "No QR code could be read from this picture."),
        CodeRefusal::TwoCodes => (
            "two_codes",
            "This picture has more than one QR code. Use a picture with one.",
        ),
        CodeRefusal::NotPaymentCode => (
            "not_payment_code",
            "This is not a payment code. If it is an old GCash or Maya code, get the newer one \
             from the app.",
        ),
        CodeRefusal::Damaged => (
            "damaged",
            "This code is damaged or was changed: its check digits do not match.",
        ),
        CodeRefusal::NotPhilippine => (
            "not_philippine",
            "This payment code is not for the Philippines and pesos.",
        ),
        CodeRefusal::UnknownKind => (
            "unknown_kind",
            "This code is neither a personal (InstaPay) nor a business (QR Ph) code.",
        ),
        CodeRefusal::NoAccount => (
            "no_account",
            "This code does not name a bank and an account.",
        ),
        CodeRefusal::OnePayment => (
            "one_payment",
            "This code is for one payment. Use the account's reusable code, without an amount.",
        ),
    };
    Refusal::error(StatusCode::BAD_REQUEST, code, Some(field), said)
}
