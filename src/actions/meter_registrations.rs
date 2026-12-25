//! Registering a meter (001 FR-003): the owner names its MAC, driver and account; the model and
//! address come from the shop's last scan when the owner leaves them out.

use laravel::http::StatusCode;
use laravel::model::create;
use laravel::str::Uuid;
use serde_json::{Map, Value, json};

use super::{Refusal, machine_channels};
use crate::models::{
    Account, AuditAction, AuditEntity, AuditEntry, Machine, Meter, MeterChannel, NewAuditEntry,
};
use crate::services::recorder::Recorder;
use crate::services::{Drivers, Scans};
use crate::support::{Mac, transaction};

#[derive(Debug, Clone)]
pub struct NewMeter {
    pub mac: Mac,
    pub driver: String,
    pub account_id: Uuid,
    pub ip: Option<String>,
    pub machine_id: Option<Uuid>,
}

/// The services registration reads; the recorder starts the new meter's poller.
pub struct Registry<'a> {
    pub drivers: &'a Drivers,
    pub scans: &'a Scans,
    pub recorder: &'a Recorder,
}

/// Registers the meter, and fits it to the machine it was given, which comes back with it.
pub async fn register(
    actor: Uuid,
    shop: Uuid,
    new: NewMeter,
    with: Registry<'_>,
    now_ms: i64,
) -> laravel::Result<(Meter, Option<Machine>)> {
    let Some(driver) = with.drivers.driver(&new.driver) else {
        return Err(Refusal::error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "unsupported_driver",
            Some("driver"),
            format!("no driver named {:?}", new.driver),
        ));
    };
    let found = with.scans.found(shop, &new.mac);
    // Without a scan, the model its reader is for (the meter itself tells it from 022 US2 on).
    let model = found
        .as_ref()
        .map_or_else(|| driver.models()[0].to_owned(), |f| f.model.clone());
    let ip = new.ip.clone().or_else(|| found.map(|f| f.ip));
    let (meter, machine, touched) = transaction::write(async || {
        let account = Account::find(new.account_id)
            .await?
            .filter(|a| a.shop_id == shop)
            .ok_or_else(|| Refusal::invalid("account_id", "no such account in this shop"))?;
        if account.vendor.as_str() != driver.vendor() {
            return Err(Refusal::invalid(
                "account_id",
                "the account is for another vendor",
            ));
        }
        let machine = match new.machine_id {
            Some(id) => Some(
                Machine::find(id)
                    .await?
                    .filter(|m| m.shop_id == shop)
                    .ok_or_else(|| {
                        Refusal::invalid("machine_id", "no such machine in this shop")
                    })?,
            ),
            None => None,
        };
        let mac = new.mac.to_string();
        if Meter::query()
            .filter(Meter::mac.eq(mac.clone()))
            .exists()
            .await?
        {
            return Err(Refusal::conflict(
                "mac_taken",
                "mac",
                "a meter with this MAC is already registered",
            ));
        }
        let meter = create!(Meter {
            shop_id: shop,
            mac: mac.clone(),
            driver: new.driver.clone(),
            account_id: Some(account.id),
            model: model.clone(),
            last_ip: ip.clone(),
            created_ms: now_ms,
        })
        .await?;
        let channel = create!(MeterChannel {
            shop_id: shop,
            meter_id: meter.id,
            number: 1,
        })
        .await?;
        let mut touched = vec![channel.id];
        let mut data = Map::new();
        data.insert("mac".into(), json!(mac));
        data.insert("driver".into(), json!(new.driver));
        data.insert("account_id".into(), json!(account.id));
        data.insert("ip".into(), json!(ip));
        data.insert("model".into(), json!(model));
        data.insert("channels".into(), json!(1));
        if let Some(m) = &machine {
            let (_, replaced) = machine_channels::fit(m, channel.id, now_ms).await?;
            if let Some(old) = replaced {
                touched.push(old);
                data.insert("replaced_channel_id".into(), json!(old));
            }
            data.insert("machine_id".into(), json!(m.id));
        }
        AuditEntry::append(NewAuditEntry {
            actor: Some(actor),
            shop: Some(shop),
            entity: AuditEntity::Meter,
            entity_id: meter.id,
            action: AuditAction::Create,
            data: Value::Object(data),
        })
        .await?;
        Ok((meter, machine, touched))
    })
    .await?;
    machine_channels::reload(&touched, with.recorder).await?;
    Ok((meter, machine))
}
