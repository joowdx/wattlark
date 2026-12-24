//! Records from a tablet (013 contracts/device-records.md `POST /records`). The number and the key
//! of each must be right. Data that cannot be read is refused when its attendant waits, and else left for the
//! action to hold, so one bad record cannot stop the ones behind it.

use laravel::str::Uuid;
use laravel::validation::Validate;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::actions::Refusal;
use crate::actions::phone_records::{Reference, Sent, Work};
use crate::actions::sale_payments::{NewPayment, NewPhoto, NewReference};
use crate::actions::sales::NewSale;
use crate::actions::stock::{NewStock, Submission};
use crate::http::requests::sales::SaleLineInput;
use crate::http::requests::stock_entries::StockLineInput;
use crate::models::{Payment, RecordKind, RefSource};
use crate::support::Money;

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
                "Name the shift or the sale by its id or its key.",
            )),
        }
    }
}

#[laravel::input]
#[validate(anyone)]
struct ShiftOpenData {
    #[validate(required, min_value(0), max_value(100_000_000))]
    opening_float_minor: i64,
}

#[laravel::input]
#[validate(anyone)]
struct ShiftCloseData {
    shift: NamedInput,
    #[validate(required, min_value(0), max_value(100_000_000))]
    counted_minor: i64,
}

#[laravel::input]
#[validate(anyone)]
struct SaleData {
    shift: NamedInput,
    #[validate(required)]
    payment: Payment,
    #[validate(
        required_if(payment, "method").message("Pick a payment method."),
        prohibited_if(payment, "cash")
    )]
    version_id: Option<Uuid>,
    #[validate(prohibited_if(payment, "cash"))]
    reference: Option<ReferenceInput>,
    #[validate(prohibited_if(payment, "cash"))]
    photo: Option<PhotoInput>,
    #[validate(required.message("Add at least one item."), max_items(50))]
    lines: Vec<SaleLineInput>,
}

fn paid_by(
    version: Option<Uuid>,
    reference: Option<ReferenceInput>,
    photo: Option<PhotoInput>,
) -> NewPayment {
    let Some(version) = version else {
        return NewPayment::Cash;
    };
    NewPayment::Method {
        version,
        reference: reference.map(|r| NewReference {
            number: r.number,
            source: r.source,
            read: r.read,
        }),
        photo: photo.map(|p| NewPhoto {
            sha256: p.sha256,
            amount_minor: p.amount_minor,
        }),
    }
}

#[laravel::input]
struct ReferenceInput {
    #[validate(required.message("Type the reference number."), max_length(64))]
    number: String,
    #[validate(required)]
    source: RefSource,
    #[validate(
        required_if(source, "corrected"),
        prohibited_unless(source, "corrected"),
        max_length(64)
    )]
    read: Option<String>,
}

#[laravel::input]
struct PhotoInput {
    #[validate(required, regex(r"\A[0-9a-f]{64}\z"))]
    sha256: String,
    /// The amount read from the receipt.
    #[validate(min_value(0))]
    amount_minor: Option<i64>,
}

#[laravel::input]
#[validate(anyone)]
struct VoidRequestData {
    sale: NamedInput,
    #[validate(
        required.message("Say why this sale should be voided."),
        regex(r"\S").message("Say why this sale should be voided."),
        max_length(200).message("Keep the reason to 200 characters.")
    )]
    reason: String,
}

#[laravel::input]
#[validate(anyone)]
struct StockData {
    #[serde(rename = "type")]
    #[validate(required)]
    kind: Submission,
    #[validate(required.message("Add at least one product."), max_items(100))]
    lines: Vec<StockLineInput>,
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
    let work = match work(kind, &key, raw["data"].clone()).await {
        Ok(work) => Some(work),
        Err(error) if attended || error.status().is_server_error() => return Err(error),
        Err(_) => None,
    };
    Ok(Sent {
        seq,
        key,
        kind,
        sign_in_id: part::<Uuid>(raw, "sign_in_id"),
        attendant: part::<Uuid>(raw, "attendant"),
        made_ms: part(raw, "made_ms"),
        time_certain: part(raw, "time_certain").unwrap_or(false),
        payload: raw.to_string(),
        work,
    })
}

fn part<T: DeserializeOwned>(raw: &Value, name: &str) -> Option<T> {
    serde_json::from_value(raw.get(name)?.clone()).ok()
}

async fn work(kind: Option<RecordKind>, key: &str, data: Value) -> laravel::Result<Work> {
    let Some(kind) = kind else {
        return Err(Refusal::invalid("kind", "This kind of record is unknown."));
    };
    Ok(match kind {
        RecordKind::ShiftOpen => {
            let data: ShiftOpenData = checked(data).await?;
            Work::ShiftOpen {
                float: Money(data.opening_float_minor),
            }
        }
        RecordKind::ShiftClose => {
            let data: ShiftCloseData = checked(data).await?;
            Work::ShiftClose {
                shift: data.shift.reference()?,
                counted: Money(data.counted_minor),
            }
        }
        RecordKind::Sale => {
            let data: SaleData = checked(data).await?;
            Work::Sale {
                shift: data.shift.reference()?,
                sale: NewSale {
                    submit_key: key.to_owned(),
                    payment: paid_by(data.version_id, data.reference, data.photo),
                    lines: data.lines.into_iter().map(Into::into).collect(),
                },
            }
        }
        RecordKind::VoidRequest => {
            let data: VoidRequestData = checked(data).await?;
            Work::VoidRequest {
                sale: data.sale.reference()?,
                reason: data.reason,
            }
        }
        RecordKind::Stock => {
            let data: StockData = checked(data).await?;
            Work::Stock(NewStock {
                submit_key: key.to_owned(),
                kind: data.kind,
                lines: data.lines.into_iter().map(Into::into).collect(),
            })
        }
    })
}

async fn checked<T: DeserializeOwned + Validate + Sync>(data: Value) -> laravel::Result<T> {
    let data: T = serde_json::from_value(data)
        .map_err(|_| Refusal::invalid("data", "This record cannot be read."))?;
    data.validate().await?;
    Ok(data)
}
