//! The first sign-in to a new meter (022 US2): with a saved account, a new login or its own
//! password, whichever the meter takes. Nothing is stored before the meter took it.

use laravel::str::Uuid;

use super::accounts::{self, NewAccount};
use super::meter_scans::nothing_there;
use super::{Refusal, sign_ins};
use crate::models::Account;
use crate::services::SecretBox;
use crate::services::drivers::FoundMeter;
use crate::services::meter_driver::{Credentials, DriverError, MeterDriver, MeterRead, SignIn};
use crate::services::meter_finder::What;
use crate::services::secret_box::Secret;

/// What the owner filled in to sign in.
#[derive(Clone, Default)]
pub struct TypedSignIn {
    pub account_id: Option<Uuid>,
    pub username: Option<String>,
    pub password: Option<Secret>,
}

/// How the new meter signs in, and so what is stored with it.
pub(super) enum FirstSignIn {
    Nothing,
    Own(Secret),
    /// A saved account, with a new password when the saved one no longer works.
    Saved(Account, Option<Secret>),
    New(NewAccount),
}

impl FirstSignIn {
    /// What the meter asks for, taken from what the owner typed.
    pub(super) async fn choose(
        shop: Uuid,
        one: &FoundMeter,
        typed: TypedSignIn,
    ) -> laravel::Result<Self> {
        let asks = match &one.found.what {
            _ if one.found.asks_password == Some(false) => SignIn::Nothing,
            What::Supported(model) => model.sign_in,
            What::Unknown(sign_in) => *sign_in,
            What::Unsupported(_) => SignIn::Nothing,
        };
        if asks != SignIn::Account && typed.account_id.is_some() {
            return Err(no_such_account());
        }
        match asks {
            SignIn::Nothing => Ok(Self::Nothing),
            SignIn::OwnPassword => Ok(Self::Own(typed_password(typed.password)?)),
            SignIn::Account => Self::account(shop, &*one.driver, typed).await,
        }
    }

    async fn account(
        shop: Uuid,
        driver: &dyn MeterDriver,
        typed: TypedSignIn,
    ) -> laravel::Result<Self> {
        let vendor = driver.vendor().unwrap_or_default();
        if let Some(id) = typed.account_id {
            let account = Account::find(id)
                .await?
                .filter(|a| a.shop_id == shop && a.vendor.as_str() == vendor)
                .ok_or_else(no_such_account)?;
            return Ok(Self::Saved(account, typed.password));
        }
        let username = typed
            .username
            .ok_or_else(|| Refusal::lacking("required", "username", "Type the login."))?;
        let password = typed_password(typed.password)?;
        accounts::check_username(shop, vendor, &username).await?;
        Ok(Self::New(NewAccount {
            vendor: vendor.to_owned(),
            username,
            password,
        }))
    }

    /// The meter's first reading, or why it gives none.
    pub(super) async fn read(
        &self,
        one: &FoundMeter,
        secrets: &SecretBox,
    ) -> laravel::Result<MeterRead> {
        let ip = &one.found.ip;
        let driver = &*one.driver;
        let credentials = self
            .credentials(secrets)
            .ok_or_else(|| self.refused(driver))?;
        sign_ins::read(driver, ip, credentials)
            .await
            .map_err(|e| match e {
                DriverError::Auth => self.refused(driver),
                DriverError::Locked => sign_ins::locked(driver),
                DriverError::NoChannels => no_channels(),
                DriverError::Unreachable(_) | DriverError::Timeout | DriverError::Another(_) => {
                    nothing_there(ip)
                }
                DriverError::Protocol(_) => Refusal::lacking(
                    "unsupported_model",
                    "ip",
                    format!("The meter at {ip} answers, but this program cannot read it."),
                ),
            })
    }

    /// None when the saved password cannot be opened any more.
    fn credentials(&self, secrets: &SecretBox) -> Option<Credentials> {
        Some(match self {
            Self::Nothing => Credentials::None,
            Self::Own(password) => Credentials::Password(password.clone().into()),
            Self::Saved(account, new) => {
                let (ct, nonce) = (&account.password_ct, &account.password_nonce);
                let password = match new {
                    Some(new) => new.clone(),
                    None => secrets.open(account.id, ct, nonce).ok()?,
                };
                Credentials::Account {
                    username: account.username.clone(),
                    password: password.into(),
                }
            }
            Self::New(new) => Credentials::Account {
                username: new.username.clone(),
                password: new.password.clone().into(),
            },
        })
    }

    fn refused(&self, driver: &dyn MeterDriver) -> laravel::Error {
        match self {
            Self::Saved(account, None) => sign_ins::refused(format!(
                "The saved password of {} was refused. Type the one you set in {}.",
                account.username,
                driver.app()
            )),
            _ => sign_ins::refused("The meter refused this password."),
        }
    }
}

pub(super) fn no_channels() -> laravel::Error {
    Refusal::lacking(
        "no_channels",
        "ip",
        "This meter answers, but measures nothing. Check its setup in its own app.",
    )
}

fn typed_password(typed: Option<Secret>) -> laravel::Result<Secret> {
    typed.ok_or_else(|| Refusal::lacking("required", "password", "Type the password."))
}

fn no_such_account() -> laravel::Error {
    Refusal::lacking(
        "invalid",
        "account_id",
        "This meter cannot sign in with that account. Choose another one.",
    )
}
