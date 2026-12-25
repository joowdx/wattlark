//! What a poller needs to know of its meter, read from the store.

use laravel::str::Uuid;

use super::{ChannelConf, MeterConf, Recorder};
use crate::actions::meters::MeterRef;
use crate::actions::{accounts, meter_passwords};
use crate::models::{
    Account, AccountStatus, Fitting, Machine, Meter, MeterChannel, PasswordStatus, Shop,
};
use crate::services::meter_driver::{Credentials, Password};

const UNREADABLE: &str = "stored password cannot be decrypted with this master key";

impl Recorder {
    /// The poller configuration, or None when the meter is disabled or unknown.
    pub(super) async fn load(&self, id: Uuid) -> laravel::Result<Option<MeterConf>> {
        let Some(meter) = Meter::find(id).await? else {
            return Ok(None);
        };
        if !meter.enabled {
            return Ok(None);
        }
        let threshold_s = Shop::find(meter.shop_id)
            .await?
            .map_or(0, |s| s.gap_threshold_s);
        let fitted = Fitting::open_for_meter(id).await?;
        let mut channels = Vec::new();
        for channel in MeterChannel::of(id).await? {
            let on = fitted.iter().find(|f| f.channel_id == channel.id);
            let machine = on.map(|f| f.machine_id);
            let profile = match machine {
                Some(m) => Machine::find(m).await?.map(|m| m.profile_id),
                None => None,
            };
            channels.push(ChannelConf {
                id: channel.id,
                number: channel.number,
                machine,
                profile,
                reversed: channel.reversed,
            });
        }
        let account = match meter.account_id {
            Some(account) => Account::find(account).await?,
            None => None,
        };
        let password_set_ms = match &account {
            Some(a) => Some(a.password_set_ms),
            None => meter.password_set_ms,
        };
        let credentials = match account {
            Some(a) => self.login(a).await?,
            None => self.own_password(&meter).await?,
        };
        Ok(Some(MeterConf {
            at: MeterRef {
                meter: id,
                shop: meter.shop_id,
                machine: Fitting::only_machine(&fitted),
            },
            mac: meter.mac.parse().expect("the store keeps canonical MACs"),
            driver: meter.driver,
            account: meter.account_id,
            ip: meter.last_ip,
            credentials,
            password_set_ms,
            open: meter.open,
            gap_threshold_ms: threshold_s * 1000,
            channels,
        }))
    }

    /// The account's login, or None when its password cannot be opened with this master key
    /// (the ciphertext stays; the owner enters the password again).
    async fn login(&self, a: Account) -> laravel::Result<Option<Credentials>> {
        match self.secrets.open(a.id, &a.password_ct, &a.password_nonce) {
            Ok(password) => Ok(Some(Credentials::Account {
                username: a.username,
                password: password.into(),
            })),
            Err(_) => {
                tracing::warn!(account = %a.id, "{UNREADABLE}");
                accounts::change_status(a.id, AccountStatus::NeedsPassword, UNREADABLE).await?;
                Ok(None)
            }
        }
    }

    /// The meter's own password, if one is stored; None when it cannot be opened, as for a login.
    async fn own_password(&self, meter: &Meter) -> laravel::Result<Option<Credentials>> {
        let (Some(ct), Some(nonce)) = (&meter.password_ct, &meter.password_nonce) else {
            return Ok(Some(Credentials::None));
        };
        match self.secrets.open(meter.id, ct, nonce) {
            Ok(password) => Ok(Some(Credentials::Password(Password::from(password)))),
            Err(_) => {
                tracing::warn!(meter = %meter.id, "{UNREADABLE}");
                meter_passwords::change_status(meter.id, PasswordStatus::NeedsPassword, UNREADABLE)
                    .await?;
                Ok(None)
            }
        }
    }
}
