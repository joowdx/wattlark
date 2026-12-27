//! Records from a tablet (013 contracts/device-records.md `POST /records`). The number and the key
//! of each must be right. Data that cannot be read is refused when its attendant waits, and else left for the
//! action to hold, so one bad record cannot stop the ones behind it.

mod asked;
mod payments;
mod photos;
mod queue;
mod receipts;
mod sales;
mod shifts;
mod stock;
mod void_requests;

use laravel::str::Uuid;
use laravel::validation::Validate;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::actions::phone_records::{Reference, Sent, Work};
use crate::actions::{Refusal, order_names};
use crate::models::RecordKind;
use payments::{PaymentData, PaymentUndoData};
use photos::PhotosData;
use queue::QueueData;
use sales::SaleData;
use shifts::{ShiftCloseData, ShiftOpenData};
use stock::StockData;
use void_requests::VoidRequestData;

#[laravel::input]
#[validate(anyone)]
pub struct StoreRecords {
    pub attended: bool,
    #[validate(required.message("Send at least one record."), max_items(50))]
    pub records: Vec<Value>,
}

/// What an earlier record made: `{ "id" }` once the server confirmed it, else `{ "key" }`.
#[laravel::input]
struct NamedInput {
    id: Option<Uuid>,
    key: Option<String>,
}

impl NamedInput {
    fn reference(self) -> laravel::Result<Reference> {
        match (self.id, self.key) {
            (Some(id), None) => Ok(Reference::Id(id)),
            (None, Some(key)) => Ok(Reference::Key(key)),
            _ => Err(Refusal::invalid(
                "data",
                "Name what it is about by its id or its key.",
            )),
        }
    }
}

impl StoreRecords {
    /// The records in the order made, or `422` when the numbers or keys are wrong.
    pub async fn read(&self) -> laravel::Result<Vec<Sent>> {
        if self.attended && self.records.len() != 1 {
            return Err(envelope("Ask for one record at a time."));
        }
        let mut sent = Vec::with_capacity(self.records.len());
        let mut last = 0;
        for raw in &self.records {
            let one = read_one(raw, self.attended).await?;
            if one.seq <= last {
                return Err(envelope("Number the records from 1 up, in the order made."));
            }
            last = one.seq;
            sent.push(one);
        }
        Ok(sent)
    }
}

fn envelope(message: &str) -> laravel::Error {
    Refusal::invalid("records", message)
}

/// What the stored `payload` of a held record asks for; None when it cannot be read.
pub async fn read_back(payload: &str) -> laravel::Result<Option<Work>> {
    let raw: Value = serde_json::from_str(payload).unwrap_or_default();
    match read_one(&raw, false).await {
        Ok(sent) => Ok(sent.work),
        Err(error) if error.status().is_server_error() => Err(error),
        Err(_) => Ok(None),
    }
}

async fn read_one(raw: &Value, attended: bool) -> laravel::Result<Sent> {
    let key = part::<String>(raw, "key").filter(|key| (16..=64).contains(&key.chars().count()));
    let (Some(seq), Some(key)) = (part(raw, "seq"), key) else {
        return Err(envelope("Each record needs its number and its key."));
    };
    let kind = part(raw, "kind");
    let mut raw = raw.clone();
    let name = raw.as_object_mut().and_then(|fields| fields.remove("name"));
    let read = async {
        let name = customers_name(name)?;
        let mut work = work(kind, &key, raw["data"].clone()).await?;
        if name.is_some() && !work.give_name(name.clone()) {
            return Err(Refusal::invalid(
                "name",
                "This record has no customer's name.",
            ));
        }
        Ok::<_, laravel::Error>((work, name))
    };
    let (work, name) = match read.await {
        Ok((work, name)) => (Some(work), name),
        Err(error) if attended || error.status().is_server_error() => {
            return Err(error);
        }
        Err(_) => (None, None),
    };
    Ok(Sent {
        seq,
        key,
        kind,
        sign_in_id: part::<Uuid>(&raw, "sign_in_id"),
        attendant: part::<Uuid>(&raw, "attendant"),
        made_ms: part(&raw, "made_ms"),
        time_certain: part(&raw, "time_certain").unwrap_or(false),
        name,
        payload: raw.to_string(),
        work,
    })
}

/// The name beside the `data`, read before anything of the record is kept.
fn customers_name(name: Option<Value>) -> laravel::Result<Option<String>> {
    match name {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(name)) => order_names::checked(Some(name)),
        Some(_) => Err(Refusal::invalid("name", "This name cannot be read.")),
    }
}

fn part<T: DeserializeOwned>(raw: &Value, name: &str) -> Option<T> {
    serde_json::from_value(raw.get(name)?.clone()).ok()
}

async fn work(kind: Option<RecordKind>, key: &str, data: Value) -> laravel::Result<Work> {
    let Some(kind) = kind else {
        return Err(Refusal::invalid("kind", "This kind of record is unknown."));
    };
    match kind {
        RecordKind::ShiftOpen => Ok(checked::<ShiftOpenData>(data).await?.work()),
        RecordKind::ShiftClose => checked::<ShiftCloseData>(data).await?.work(),
        RecordKind::Sale => checked::<SaleData>(data).await?.work(key),
        RecordKind::VoidRequest => checked::<VoidRequestData>(data).await?.work(),
        RecordKind::Stock => Ok(checked::<StockData>(data).await?.work(key)),
        RecordKind::Queue => checked::<QueueData>(data).await?.work(key).await,
        RecordKind::Payment => checked::<PaymentData>(data).await?.work(key),
        RecordKind::PaymentUndo => checked::<PaymentUndoData>(data).await?.work(),
        RecordKind::Photos => checked::<PhotosData>(data).await?.work(key),
    }
}

async fn checked<T: DeserializeOwned + Validate + Sync>(data: Value) -> laravel::Result<T> {
    let data: T = serde_json::from_value(data)
        .map_err(|_| Refusal::invalid("data", "This record cannot be read."))?;
    data.validate().await?;
    Ok(data)
}
