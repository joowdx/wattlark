use laravel::str::Uuid;
use serde_json::Value;

use super::NamedInput;
use super::receipts::receipt;
use crate::actions::order_additions::{AddedOn, NewAddition};
use crate::actions::phone_records::Work;
use crate::actions::sale_add_ons::NewAddOn;
use crate::actions::sale_packages::NewLinePart;
use crate::actions::sale_payments::{NewPayment, NewPhoto, NewReference};
use crate::actions::sale_photos::{self, Taken};
use crate::actions::sales::{NewLine, NewSale};
use crate::models::{AskedFor, Asks, NoPhoto, Payment, RefSource};

#[laravel::input]
#[validate(anyone)]
pub(super) struct SaleData {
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
    #[validate(required_without(order).message("Add at least one item."), max_items(50))]
    lines: Option<Vec<LineData>>,
    /// The order that it adds to (024). It has no lines then, and no number of its own.
    #[validate(prohibits(lines, order_number))]
    order: Option<NamedInput>,
    /// What it adds, to the lines of that order's first sale.
    #[validate(required_with(order).message("Add at least one item."), prohibits(lines), max_items(200))]
    add_ons: Option<Vec<AddedOnData>>,
    /// The one of its own numbers that the tablet gave the order of a wash, a dry or a tracked service.
    order_number: Option<i64>,
}

#[laravel::input]
struct LineData {
    #[validate(required)]
    item_id: Uuid,
    #[validate(required, min_value(1), max_value(999))]
    quantity: i64,
    #[validate(required)]
    shown_minor: i64,
    #[validate(prohibited.message("A sale names no machine."))]
    machine_id: Option<Uuid>,
    /// What the tablet showed in one package.
    #[validate(max_items(99))]
    parts: Option<Vec<PartData>>,
    asks_photo: Option<Asks>,
    asks_name: Option<Asks>,
    tracked: Option<bool>,
    photos: Option<Vec<TakenInput>>,
    #[validate(one_of("camera", "space"))]
    no_photo: Option<NoPhoto>,
    /// What was taken with its single items (024).
    #[validate(max_items(200))]
    add_ons: Option<Vec<AddOnData>>,
}

#[laravel::input]
struct AddOnData {
    /// The single item of the line.
    #[validate(required, min_value(1))]
    piece: i64,
    #[validate(required)]
    item_id: Uuid,
    #[validate(required, min_value(1), max_value(99))]
    quantity: i64,
    #[validate(required, min_value(1))]
    shown_minor: i64,
    asks_photo: Option<Asks>,
    asks_name: Option<Asks>,
    tracked: Option<bool>,
    /// Only when this requires a photo and its line does not.
    #[validate(one_of("camera", "space"))]
    no_photo: Option<NoPhoto>,
}

/// An add-on that is taken later. No photo or name is asked for with it.
#[laravel::input]
struct AddedOnData {
    /// The number of the line in the first sale of the order.
    #[validate(required, min_value(1))]
    line: i64,
    #[validate(required, min_value(1))]
    piece: i64,
    #[validate(required)]
    item_id: Uuid,
    #[validate(required, min_value(1), max_value(99))]
    quantity: i64,
    #[validate(required, min_value(1))]
    shown_minor: i64,
    asks_photo: Option<Asks>,
    asks_name: Option<Asks>,
    tracked: Option<bool>,
}

/// One part of a package, with the pick for a choice.
#[laravel::input]
struct PartData {
    #[validate(required)]
    item_id: Uuid,
    #[validate(required, min_value(1), max_value(99))]
    quantity: i64,
    asks_photo: Option<Asks>,
    asks_name: Option<Asks>,
    tracked: Option<bool>,
    photos: Option<Vec<TakenInput>>,
    #[validate(one_of("camera", "space"))]
    no_photo: Option<NoPhoto>,
}

/// A photo taken for a line or a part. Its file comes later, on its own.
#[laravel::input]
struct TakenInput {
    /// The single item; the sale knows how many there are.
    #[validate(required, min_value(1))]
    piece: i64,
    #[validate(required, regex(r"\A[0-9a-f]{64}\z"))]
    sha256: String,
    #[validate(required, min_value(0), max_value(86_400_000))]
    before_ms: i64,
}

#[laravel::input]
pub(super) struct ReferenceInput {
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
pub(super) struct PhotoInput {
    #[validate(required, regex(r"\A[0-9a-f]{64}\z"))]
    sha256: String,
    /// The amount read from the receipt.
    #[validate(min_value(0))]
    amount_minor: Option<i64>,
    /// What else was read from it; never a reason to refuse the record.
    receipt: Option<Value>,
}

impl SaleData {
    pub(super) fn work(self, key: &str) -> laravel::Result<Work> {
        let shift = self.shift.reference()?;
        let submit_key = key.to_owned();
        let payment = paid_by(self.payment, self.version_id, self.reference, self.photo);
        if let Some(order) = self.order {
            let add_ons = self.add_ons.into_iter().flatten();
            return Ok(Work::Addition {
                shift,
                order: order.reference()?,
                addition: NewAddition {
                    submit_key,
                    payment,
                    add_ons: add_ons.map(Into::into).collect(),
                },
            });
        }
        Ok(Work::Sale {
            shift,
            sale: NewSale {
                submit_key,
                payment,
                lines: self.lines.into_iter().flatten().map(Into::into).collect(),
                order_number: self.order_number,
                name: None,
            },
        })
    }
}

impl From<LineData> for NewLine {
    fn from(line: LineData) -> Self {
        Self {
            item_id: line.item_id,
            quantity: line.quantity,
            shown_minor: line.shown_minor,
            parts: line.parts.into_iter().flatten().map(Into::into).collect(),
            asked: Some(asked(line.asks_photo, line.asks_name, line.tracked)),
            taken: taken(line.photos, line.no_photo),
            add_ons: line.add_ons.into_iter().flatten().map(Into::into).collect(),
        }
    }
}

impl From<AddOnData> for NewAddOn {
    fn from(add_on: AddOnData) -> Self {
        Self {
            piece: add_on.piece,
            item_id: add_on.item_id,
            quantity: add_on.quantity,
            shown_minor: add_on.shown_minor,
            asked: Some(asked(add_on.asks_photo, add_on.asks_name, add_on.tracked)),
            no_photo: add_on.no_photo,
        }
    }
}

impl From<AddedOnData> for AddedOn {
    fn from(added: AddedOnData) -> Self {
        Self {
            line_no: added.line,
            add_on: NewAddOn {
                piece: added.piece,
                item_id: added.item_id,
                quantity: added.quantity,
                shown_minor: added.shown_minor,
                asked: Some(asked(added.asks_photo, added.asks_name, added.tracked)),
                no_photo: None,
            },
        }
    }
}

impl From<PartData> for NewLinePart {
    fn from(part: PartData) -> Self {
        Self {
            item_id: part.item_id,
            quantity: part.quantity,
            asked: Some(asked(part.asks_photo, part.asks_name, part.tracked)),
            taken: taken(part.photos, part.no_photo),
        }
    }
}

/// What the tablet asked for when it sold; what it does not say it did not ask (021 FR-020).
fn asked(photo: Option<Asks>, name: Option<Asks>, tracked: Option<bool>) -> AskedFor {
    AskedFor {
        photo: photo.unwrap_or(Asks::No),
        name: name.unwrap_or(Asks::No),
        tracked: tracked.unwrap_or(false),
    }
}

fn taken(photos: Option<Vec<TakenInput>>, no_photo: Option<NoPhoto>) -> Taken {
    let photos = photos.into_iter().flatten();
    let photos = photos.map(|photo| sale_photos::NewPhoto {
        piece: photo.piece,
        sha256: photo.sha256,
        before_ms: photo.before_ms,
    });
    Taken {
        photos: photos.collect(),
        no_photo,
    }
}

pub(super) fn paid_by(
    payment: Payment,
    version: Option<Uuid>,
    reference: Option<ReferenceInput>,
    photo: Option<PhotoInput>,
) -> NewPayment {
    if payment == Payment::Later {
        return NewPayment::Later;
    }
    let Some(version) = version else {
        return NewPayment::Cash;
    };
    NewPayment::Method {
        version,
        reference: reference.map(|r| NewReference::new(r.number, r.source, r.read)),
        photo: photo.map(|p| NewPhoto {
            sha256: p.sha256,
            amount_minor: p.amount_minor,
            receipt: p.receipt.as_ref().map(receipt).map(Box::new),
        }),
    }
}
