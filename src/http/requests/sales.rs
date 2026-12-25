//! A sale from the counter (003 US1): its lines, cash, later (014 US8) or the version of a payment
//! method with a typed reference (015), the page's `submit_key` (research R6), and where the page said
//! the sale would go.

use laravel::http::UploadedFile;
use laravel::str::Uuid;
use laravel::validation::InvalidInput;

use crate::actions::sale_packages::NewLinePart;
use crate::actions::sale_payments::{NewPayment, NewReference};
use crate::actions::sale_photos::{NewPhoto, Taken};
use crate::actions::sales::{NewLine, NewSale};
use crate::actions::service_photos::LightPhoto;
use crate::models::{NoPhoto, Payment, RefSource};
use crate::support::pictures::PictureRefusal;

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
    /// The files of all its photos, already made smaller (`smaller_photos`). A line has its places in
    /// this list, as a form has its files at the top (021 research R9). The framework takes no form
    /// with more than 20.
    pub photos: Option<Vec<UploadedFile>>,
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
    pub photos: Option<Vec<usize>>,
    pub skip_photo: Option<bool>,
}

/// One part of a package, with the pick for a choice.
#[laravel::input]
pub struct SalePartInput {
    #[validate(required.message("Pick an item."))]
    pub item_id: Uuid,
    #[validate(required, min_value(1), max_value(99))]
    pub quantity: i64,
    pub photos: Option<Vec<usize>>,
    pub skip_photo: Option<bool>,
}

/// The files of a sale, in their order; None is one that is not a light photo.
struct Files<'a>(&'a [Option<LightPhoto>]);

impl Files<'_> {
    /// What the owner took for the line or part at `field`.
    fn taken(
        &self,
        field: &str,
        places: Option<Vec<usize>>,
        skipped: Option<bool>,
    ) -> Result<Taken, InvalidInput> {
        let at = |place: usize| self.0.get(place).and_then(Option::as_ref);
        // It is taken from a file, so its time is that of the sale.
        let photo = |file: &LightPhoto| NewPhoto {
            sha256: file.sha256.clone(),
            before_ms: 0,
        };
        let photos = places.into_iter().flatten();
        let photos: Option<Vec<NewPhoto>> = photos.map(|place| at(place).map(photo)).collect();
        let Some(photos) = photos else {
            let mut errors = InvalidInput::new();
            errors.add(
                format!("{field}.photos"),
                PictureRefusal::Unreadable.to_string(),
            );
            return Err(errors);
        };
        let no_photo = (skipped == Some(true)).then_some(NoPhoto::Skipped);
        Ok(Taken { photos, no_photo })
    }

    fn part(&self, field: &str, part: SalePartInput) -> Result<NewLinePart, InvalidInput> {
        Ok(NewLinePart {
            item_id: part.item_id,
            quantity: part.quantity,
            asked: None,
            taken: self.taken(field, part.photos, part.skip_photo)?,
        })
    }

    fn line(&self, field: &str, line: SaleLineInput) -> Result<NewLine, InvalidInput> {
        let parts = line.parts.into_iter().flatten().enumerate();
        let part = |(i, part)| self.part(&format!("{field}.parts.{i}"), part);
        Ok(NewLine {
            item_id: line.item_id,
            quantity: line.quantity,
            shown_minor: line.shown_minor,
            parts: parts.map(part).collect::<Result<_, _>>()?,
            asked: None,
            taken: self.taken(field, line.photos, line.skip_photo)?,
        })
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

impl StoreSale {
    /// The sale with `files`, those of its `photos`.
    pub fn sale(self, files: &[Option<LightPhoto>]) -> Result<NewSale, InvalidInput> {
        let files = Files(files);
        let lines = self.lines.into_iter().enumerate();
        let line = |(i, line)| files.line(&format!("lines.{i}"), line);
        Ok(NewSale {
            submit_key: self.submit_key,
            payment: paid_by(self.payment, self.version_id, self.reference),
            lines: lines.map(line).collect::<Result<_, _>>()?,
            order_number: None,
            name: self.name,
        })
    }
}
