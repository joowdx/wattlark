//! A sale from the counter (003 US1): its lines, cash, later (014 US8) or the version of a payment
//! method with a typed reference (015), the page's `submit_key` (research R6), and where the page said
//! the sale would go.

use laravel::str::Uuid;

use crate::actions::sale_add_ons::NewAddOn;
use crate::actions::sale_packages::NewLinePart;
use crate::actions::sale_payments::{NewPayment, NewReference};
use crate::actions::sale_photos::{NewPhoto, Taken};
use crate::actions::sales::{NewLine, NewSale};
use crate::models::{NoPhoto, Payment, RefSource};

#[laravel::input]
#[validate(authenticated)]
pub struct StoreSale {
    /// The open shift the Counter showed, or null when it showed none (011 AS1-5).
    #[validate(present)]
    pub shift_id: Option<Uuid>,
    #[validate(required, max_length(64))]
    pub submit_key: String,
    #[validate(required)]
    pub payment: Payment,
    #[validate(
        required_if(payment, "method").message("Pick a payment method."),
        prohibited_unless(payment, "method")
    )]
    pub version_id: Option<Uuid>,
    #[validate(prohibited_unless(payment, "method"), max_length(64))]
    pub reference: Option<String>,
    #[validate(required.message("Add at least one item."), max_items(50))]
    pub lines: Vec<SaleLineInput>,
    /// The customer's.
    pub name: Option<String>,
}

#[laravel::input]
pub struct SaleLineInput {
    #[validate(required.message("Pick an item."))]
    pub item_id: Uuid,
    #[validate(required, min_value(1), max_value(999))]
    pub quantity: i64,
    #[validate(required)]
    pub shown_minor: i64,
    /// What the page showed in one package.
    #[validate(max_items(99))]
    pub parts: Option<Vec<SalePartInput>>,
    pub photos: Option<Vec<ChosenInput>>,
    pub skip_photo: Option<bool>,
    /// What was taken with its single items (024).
    #[validate(max_items(200))]
    pub add_ons: Option<Vec<AddOnInput>>,
}

#[laravel::input]
pub struct AddOnInput {
    /// The single item of the line.
    #[validate(required, min_value(1))]
    pub piece: i64,
    #[validate(required.message("Pick an item."))]
    pub item_id: Uuid,
    #[validate(required, min_value(1), max_value(99))]
    pub quantity: i64,
    #[validate(required, min_value(1))]
    pub shown_minor: i64,
    /// Only this requires a photo, not its line.
    pub skip_photo: Option<bool>,
}

/// One part of a package, with the pick for a choice.
#[laravel::input]
pub struct SalePartInput {
    #[validate(required.message("Pick an item."))]
    pub item_id: Uuid,
    #[validate(required, min_value(1), max_value(99))]
    pub quantity: i64,
    pub photos: Option<Vec<ChosenInput>>,
    pub skip_photo: Option<bool>,
}

/// A picture that the server keeps as a draft (`smaller_photos`), for one single item.
#[laravel::input]
pub struct ChosenInput {
    #[validate(required, min_value(1))]
    pub piece: i64,
    #[validate(required, regex(r"\A[0-9a-f]{64}\z"))]
    pub sha256: String,
}

fn taken(photos: Option<Vec<ChosenInput>>, skipped: Option<bool>) -> Taken {
    let photo = |photo: ChosenInput| NewPhoto {
        piece: photo.piece,
        sha256: photo.sha256,
        // It is taken from a file, so its time is that of the sale.
        before_ms: 0,
    };
    Taken {
        photos: photos.into_iter().flatten().map(photo).collect(),
        no_photo: self::skipped(skipped),
    }
}

fn skipped(photo: Option<bool>) -> Option<NoPhoto> {
    (photo == Some(true)).then_some(NoPhoto::Skipped)
}

impl From<SalePartInput> for NewLinePart {
    fn from(part: SalePartInput) -> Self {
        Self {
            item_id: part.item_id,
            quantity: part.quantity,
            asked: None,
            taken: taken(part.photos, part.skip_photo),
        }
    }
}

impl From<SaleLineInput> for NewLine {
    fn from(line: SaleLineInput) -> Self {
        Self {
            item_id: line.item_id,
            quantity: line.quantity,
            shown_minor: line.shown_minor,
            parts: line.parts.into_iter().flatten().map(Into::into).collect(),
            asked: None,
            taken: taken(line.photos, line.skip_photo),
            add_ons: line.add_ons.into_iter().flatten().map(Into::into).collect(),
        }
    }
}

impl From<AddOnInput> for NewAddOn {
    fn from(add_on: AddOnInput) -> Self {
        Self {
            piece: add_on.piece,
            item_id: add_on.item_id,
            quantity: add_on.quantity,
            shown_minor: add_on.shown_minor,
            asked: None,
            no_photo: skipped(add_on.skip_photo),
        }
    }
}

/// The browser has no camera, so its reference is always typed.
pub(super) fn paid_by(
    payment: Payment,
    version: Option<Uuid>,
    reference: Option<String>,
) -> NewPayment {
    if payment == Payment::Later {
        return NewPayment::Later;
    }
    let Some(version) = version else {
        return NewPayment::Cash;
    };
    let typed = |number| NewReference {
        number,
        source: RefSource::Typed,
        read: None,
    };
    NewPayment::Method {
        version,
        reference: reference.map(typed),
        photo: None,
    }
}

impl From<StoreSale> for NewSale {
    fn from(sale: StoreSale) -> Self {
        Self {
            submit_key: sale.submit_key,
            payment: paid_by(sale.payment, sale.version_id, sale.reference),
            lines: sale.lines.into_iter().map(Into::into).collect(),
            order_number: None,
            name: sale.name,
        }
    }
}
