//! The rows of the Meters page, which the API answers with too (022 http.md "Props").

use std::collections::HashMap;

use laravel::str::Uuid;
use serde::Serialize;

use super::shown_meters::{ShownMeter, sign_in};
use super::{MachineResource, StatusState, labels};
use crate::actions::meter_states::{self, FittedChannel, ShopMeter};
use crate::models::{Account, AccountStatus, Meter, PasswordStatus, Shop};
use crate::services::meter_driver::SignIn;
use crate::services::{ChannelLive, Drivers};

/// A meter of the shop: what it is, where it answers now, its state and how it signs in.
#[derive(Debug, Serialize)]
pub struct MeterRow {
    pub id: Uuid,
    pub mac: String,
    pub ip: Option<String>,
    #[serde(flatten)]
    pub shown: ShownMeter,
    pub name: Option<String>,
    pub app: &'static str,
    pub has_switch: bool,
    pub enabled: bool,
    pub state: StatusState,
    /// The state in words, by the gap cause's side (009 US5).
    pub word: &'static str,
    pub sign_in: &'static str,
    pub account_id: Option<Uuid>,
    /// Of its account, or of its own password.
    pub password_set_ms: Option<i64>,
    /// Missing or refused.
    pub password_needed: bool,
    /// It could have a password of its own, and none is set.
    pub open: bool,
    pub channels: Vec<ChannelRow>,
}

#[derive(Debug, Serialize)]
pub struct ChannelRow {
    pub id: Uuid,
    pub number: i64,
    pub machine_id: Option<Uuid>,
    pub reversed: bool,
    pub last_reading: Option<LastPower>,
}

#[derive(Debug, Serialize)]
pub struct LastPower {
    pub ts_ms: i64,
    pub power_w: f64,
}

/// A login a new meter can sign in with.
#[derive(Debug, Serialize)]
pub struct AccountOption {
    pub id: Uuid,
    pub maker: &'static str,
    pub username: String,
}

/// What a page's meters are read from: the drivers' words and what the pollers say now.
#[derive(Clone, Copy)]
pub struct MeterSources<'a> {
    pub drivers: &'a Drivers,
    pub live: &'a HashMap<Uuid, ChannelLive>,
    pub now_ms: i64,
}

impl MeterRow {
    /// The shop's meters, the oldest first.
    pub async fn listed(shop: &Shop, from: MeterSources<'_>) -> laravel::Result<Vec<Self>> {
        let accounts: HashMap<Uuid, Account> = Account::query()
            .filter(Account::shop_id.eq(shop.id))
            .get()
            .await?
            .into_iter()
            .map(|account| (account.id, account))
            .collect();
        let meters = meter_states::of_meters(shop, from.live, from.now_ms).await?;
        Ok(meters
            .into_iter()
            .map(|one| {
                let account = one.meter.account_id.and_then(|id| accounts.get(&id));
                Self::new(one, account, from.drivers)
            })
            .collect())
    }

    /// In the order of `machines`, the meters on none of them last.
    pub async fn all(
        shop: &Shop,
        machines: &[MachineResource],
        from: MeterSources<'_>,
    ) -> laravel::Result<Vec<Self>> {
        let mut rows = Self::listed(shop, from).await?;
        let place = |id: Uuid| machines.iter().position(|m| m.id == id);
        rows.sort_by_key(|row| {
            let on = row.channels.iter().filter_map(|c| c.machine_id);
            on.filter_map(place).min().unwrap_or(machines.len())
        });
        Ok(rows)
    }

    pub async fn load(meter: Uuid, from: MeterSources<'_>) -> laravel::Result<Self> {
        let shop = Shop::find_or_fail(Meter::find_or_fail(meter).await?.shop_id).await?;
        let rows = Self::listed(&shop, from).await?;
        rows.into_iter()
            .find(|row| row.id == meter)
            .ok_or_else(|| laravel::Error::msg("a meter without channels"))
    }

    fn new(one: ShopMeter, account: Option<&Account>, drivers: &Drivers) -> Self {
        let ShopMeter {
            meter,
            state,
            channels,
        } = one;
        let model = drivers.model(&meter.driver, &meter.model);
        let sign_in = sign_in(&meter, model);
        let (password_set_ms, password_needed) = match sign_in {
            SignIn::Account => (
                account.map(|a| a.password_set_ms),
                account.is_none_or(|a| a.status == AccountStatus::NeedsPassword),
            ),
            SignIn::OwnPassword => (
                meter.password_set_ms,
                meter.password_status == PasswordStatus::NeedsPassword
                    || (meter.password_ct.is_none() && !meter.open),
            ),
            SignIn::Nothing => (None, false),
        };
        Self {
            id: meter.id,
            ip: state.ip,
            shown: ShownMeter::of(&meter, drivers),
            app: drivers.meters(&meter.driver).map_or("", |d| d.app()),
            has_switch: model.is_some_and(|m| m.switch),
            enabled: meter.enabled,
            word: labels::meter_state(state.state, state.gap_cause),
            state: state.state,
            sign_in: sign_in.as_str(),
            account_id: meter.account_id,
            password_set_ms,
            password_needed,
            open: sign_in == SignIn::OwnPassword && meter.open && !password_needed,
            channels: channels.into_iter().map(Into::into).collect(),
            mac: meter.mac,
            name: meter.name,
        }
    }
}

impl From<FittedChannel> for ChannelRow {
    fn from(one: FittedChannel) -> Self {
        Self {
            id: one.channel.id,
            number: one.channel.number,
            machine_id: one.machine,
            reversed: one.channel.reversed,
            last_reading: one.state.last_reading.map(|r| LastPower {
                ts_ms: r.ts_ms,
                power_w: r.power_w,
            }),
        }
    }
}

impl AccountOption {
    /// The shop's accounts by login.
    pub async fn listed(shop: Uuid, drivers: &Drivers) -> laravel::Result<Vec<Self>> {
        let accounts = Account::query()
            .filter(Account::shop_id.eq(shop))
            .order_by(Account::username)
            .get()
            .await?;
        Ok(accounts
            .into_iter()
            .map(|account| Self {
                id: account.id,
                maker: drivers
                    .of_vendor(&account.vendor)
                    .map_or("", |driver| driver.maker()),
                username: account.username,
            })
            .collect())
    }
}

/// A channel a machine can be fitted with, on the Machines page (022 AS4-6).
#[derive(Debug, Serialize)]
pub struct MachineChannel {
    pub channel_id: Uuid,
    pub channel: i64,
    pub channels: usize,
    pub mac: String,
    pub maker: &'static str,
    pub model: String,
    pub power_w: Option<f64>,
    pub enabled: bool,
    pub machine_id: Option<Uuid>,
}

impl MachineChannel {
    /// Every channel of every meter.
    pub async fn listed(shop: &Shop, from: MeterSources<'_>) -> laravel::Result<Vec<Self>> {
        let meters = MeterRow::listed(shop, from).await?;
        Ok(meters.into_iter().flat_map(Self::of).collect())
    }

    fn of(row: MeterRow) -> Vec<Self> {
        let several = row.channels.len();
        row.channels
            .into_iter()
            .map(|channel| Self {
                channel_id: channel.id,
                channel: channel.number,
                channels: several,
                mac: row.mac.clone(),
                maker: row.shown.maker,
                model: row.shown.model.clone(),
                power_w: channel.last_reading.map(|r| r.power_w),
                enabled: row.enabled,
                machine_id: channel.machine_id,
            })
            .collect()
    }
}
