//! Adding a meter (022 US2): what answers at its address is asked again, the sign-in is tried,
//! and then the meter, its channels, its account or password and its machine are stored together.

use laravel::model::create;
use laravel::str::Uuid;
use serde_json::{Map, Value, json};

use super::first_sign_ins::{FirstSignIn, TypedSignIn, no_channels};
use super::meter_scans::{at_address, private_address};
use super::{Refusal, accounts, machine_channels, meter_passwords};
use crate::models::{
    Account, AuditAction, AuditEntity, AuditEntry, Fitting, Machine, Meter, MeterChannel,
    NewAuditEntry,
};
use crate::services::drivers::FoundMeter;
use crate::services::meter_driver::{ChannelRead, MeterRead};
use crate::services::meter_finder::What;
use crate::services::recorder::{Recorder, SIGN_FROM_W};
use crate::services::{Drivers, SecretBox};
use crate::support::{Mac, transaction};

#[derive(Clone)]
pub struct NewMeter {
    pub mac: Mac,
    pub ip: String,
    pub sign_in: TypedSignIn,
    /// Counts only for a meter with one channel.
    pub machine_id: Option<Uuid>,
    /// Takes the machine off the meter it is on.
    pub move_it: bool,
}

/// The services registration needs; the recorder starts the new meter's poller.
pub struct Registry<'a> {
    pub drivers: &'a Drivers,
    pub secrets: &'a SecretBox,
    pub recorder: &'a Recorder,
}

/// Who adds the meter, where and when.
#[derive(Clone, Copy)]
struct By {
    actor: Uuid,
    shop: Uuid,
    now_ms: i64,
}

/// Registers the meter, and fits it to the machine it was given, which comes back with it.
pub async fn register(
    actor: Uuid,
    shop: Uuid,
    new: NewMeter,
    with: Registry<'_>,
    now_ms: i64,
) -> laravel::Result<(Meter, Option<Machine>)> {
    let by = By {
        actor,
        shop,
        now_ms,
    };
    let ip = private_address(&new.ip)?;
    let one = at_address(with.drivers, &ip).await?;
    check_same(&one, &new.mac)?;
    check_free(&new.mac, shop).await?;
    let sign_in = FirstSignIn::choose(shop, &one, new.sign_in.clone()).await?;
    let read = sign_in.read(&one, with.secrets).await?;
    check_read(&one, &read, &new.mac)?;
    let (meter, machine, touched) = transaction::write(async || {
        check_free(&new.mac, shop).await?;
        let machine = machine(&new, &read, with.drivers, shop).await?;
        let account = save_account(by, &sign_in, with.secrets).await?;
        let meter = store(by, &one, &read, account.as_ref()).await?;
        if let FirstSignIn::Own(password) = &sign_in {
            meter_passwords::seal(meter.id, password, with.secrets, now_ms).await?;
        }
        let channels = store_channels(&meter, &read).await?;
        let mut touched: Vec<Uuid> = channels.iter().map(|c| c.id).collect();
        AuditEntry::append(NewAuditEntry {
            actor: Some(actor),
            shop: Some(shop),
            entity: AuditEntity::Meter,
            entity_id: meter.id,
            action: AuditAction::Create,
            data: facts(&meter, account.as_ref(), channels.len()),
        })
        .await?;
        if let Some(machine) = &machine {
            touched.extend(machine_channels::assign(actor, machine, touched[0], now_ms).await?);
        }
        Ok((Meter::find_or_fail(meter.id).await?, machine, touched))
    })
    .await?;
    machine_channels::reload(&touched, with.recorder).await?;
    if let FirstSignIn::Saved(account, Some(_)) = &sign_in {
        with.recorder.reload_account(account.id).await?;
    }
    with.recorder.show_first(&meter, &read, now_ms).await?;
    Ok((meter, machine))
}

/// The meter the owner chose is still the one at that address, and one this program reads.
fn check_same(one: &FoundMeter, chosen: &Mac) -> laravel::Result<()> {
    if &one.found.mac != chosen {
        return Err(other_meter());
    }
    match &one.found.what {
        What::Unsupported(called) => Err(unsupported(called)),
        _ => Ok(()),
    }
}

fn check_read(one: &FoundMeter, read: &MeterRead, chosen: &Mac) -> laravel::Result<()> {
    if &read.mac != chosen {
        return Err(other_meter());
    }
    if one.driver.model(&read.model).is_none() {
        let called = format!("{} {}", one.driver.maker(), read.model);
        return Err(unsupported(&called));
    }
    if read.channels.is_empty() {
        return Err(no_channels());
    }
    Ok(())
}

fn other_meter() -> laravel::Error {
    let status = laravel::http::StatusCode::CONFLICT;
    let message = "Another meter answers there now. Look again.";
    Refusal::error(status, "other_meter", None, message)
}

fn unsupported(called: &str) -> laravel::Error {
    let message = format!("{called} is not supported yet.");
    Refusal::lacking("unsupported_model", "ip", message)
}

async fn check_free(mac: &Mac, shop: Uuid) -> laravel::Result<()> {
    let known = Meter::query()
        .filter(Meter::mac.eq(mac.to_string()))
        .first()
        .await?;
    match known {
        None => Ok(()),
        Some(meter) if meter.shop_id == shop => Err(Refusal::conflict(
            "mac_taken",
            "mac",
            "This meter is already in this shop.",
        )),
        Some(_) => Err(Refusal::conflict(
            "other_shop",
            "mac",
            "This meter is already in another shop.",
        )),
    }
}

/// The machine for a meter with one channel, free or meant to move.
async fn machine(
    new: &NewMeter,
    read: &MeterRead,
    drivers: &Drivers,
    shop: Uuid,
) -> laravel::Result<Option<Machine>> {
    let Some(id) = new.machine_id.filter(|_| read.channels.len() == 1) else {
        return Ok(None);
    };
    let machine = machine_channels::machine_of(shop, id, "machine_id").await?;
    if !new.move_it
        && let Some(open) = Fitting::open_for_machine(id).await?
    {
        return Err(machine_channels::machine_taken(
            &machine,
            open.channel_id,
            drivers,
            "machine_id",
        )
        .await?);
    }
    Ok(Some(machine))
}

async fn save_account(
    by: By,
    sign_in: &FirstSignIn,
    secrets: &SecretBox,
) -> laravel::Result<Option<Account>> {
    Ok(match sign_in {
        FirstSignIn::Nothing | FirstSignIn::Own(_) => None,
        FirstSignIn::Saved(account, None) => Some(account.clone()),
        FirstSignIn::Saved(account, Some(password)) => {
            let now_ms = by.now_ms;
            Some(accounts::replace_password(by.actor, account, password, secrets, now_ms).await?)
        }
        FirstSignIn::New(new) => {
            Some(accounts::create(by.actor, by.shop, new, secrets, by.now_ms).await?)
        }
    })
}

async fn store(
    by: By,
    one: &FoundMeter,
    read: &MeterRead,
    account: Option<&Account>,
) -> laravel::Result<Meter> {
    create!(Meter {
        shop_id: by.shop,
        mac: read.mac.to_string(),
        driver: one.driver.name().to_owned(),
        model: read.model.clone(),
        name: one.found.name.clone(),
        account_id: account.map(|a| a.id),
        open: read.open,
        last_ip: Some(one.found.ip.clone()),
        created_ms: by.now_ms,
    })
    .await
}

async fn store_channels(meter: &Meter, read: &MeterRead) -> laravel::Result<Vec<MeterChannel>> {
    let mut channels = Vec::with_capacity(read.channels.len());
    for (number, told) in (1..).zip(&read.channels) {
        let reversed = matches!(told, ChannelRead::Sample(s) if s.power_w <= -SIGN_FROM_W);
        channels.push(
            create!(MeterChannel {
                shop_id: meter.shop_id,
                meter_id: meter.id,
                number,
                reversed,
            })
            .await?,
        );
    }
    Ok(channels)
}

/// What the change history keeps of a new meter; never a password.
fn facts(meter: &Meter, account: Option<&Account>, channels: usize) -> Value {
    let mut data = Map::new();
    data.insert("mac".into(), json!(meter.mac));
    data.insert("driver".into(), json!(meter.driver));
    data.insert("model".into(), json!(meter.model));
    data.insert("channels".into(), json!(channels));
    data.insert("ip".into(), json!(meter.last_ip));
    if let Some(account) = account {
        data.insert("account_id".into(), json!(account.id));
        data.insert("username".into(), json!(account.username));
    }
    Value::Object(data)
}
