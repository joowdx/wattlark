use laravel::str::Uuid;

use super::NamedInput;
use crate::actions::phone_records::Work;
use crate::actions::sale_payments::{NewPayment, NewPhoto, NewReference};
use crate::actions::sales::NewSale;
use crate::http::requests::sales::SaleLineInput;
use crate::models::{Payment, RefSource};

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
    #[validate(required.message("Add at least one item."), max_items(50))]
    lines: Vec<SaleLineInput>,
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

impl SaleData {
    pub(super) fn work(self, key: &str) -> laravel::Result<Work> {
        Ok(Work::Sale {
            shift: self.shift.reference()?,
            sale: NewSale {
                submit_key: key.to_owned(),
                payment: paid_by(self.version_id, self.reference, self.photo),
                lines: self.lines.into_iter().map(Into::into).collect(),
            },
        })
    }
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
