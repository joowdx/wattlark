//! The photos a sale has for what its items ask for (021 FR-007, FR-016): what the seller took, whether
//! an item can have it, and its rows. The files arrive on their own (`service_photos`).

use laravel::model::create;
use laravel::str::Uuid;

use super::sale_pricing::Priced;
use crate::models::{AskedFor, Asks, NoPhoto, SaleLine, SaleLinePart, ServicePhoto};

/// The most photos of one line, or of one item in a package.
const MOST: usize = 5;

/// What the seller took for one line or for one item in a package.
#[derive(Clone, Debug, Default)]
pub struct Taken {
    /// In the order taken.
    pub photos: Vec<NewPhoto>,
    /// Why a required photo is missing.
    pub no_photo: Option<NoPhoto>,
}

#[derive(Clone, Debug)]
pub struct NewPhoto {
    pub sha256: String,
    /// How long before the sale it was taken.
    pub before_ms: i64,
}

impl Taken {
    /// What counts for an item that asked for this: the page may have shown "Skip photo" from before
    /// the owner changed the item.
    pub(super) fn for_asked(&self, asked: AskedFor) -> Self {
        let mut taken = self.clone();
        if taken.no_photo == Some(NoPhoto::Skipped) && !self.is_missing(asked) {
            taken.no_photo = None;
        }
        taken
    }

    fn is_missing(&self, asked: AskedFor) -> bool {
        asked.photo == Asks::Required && self.photos.is_empty()
    }

    /// The field and the message when an item called `name` that asked for this cannot have it.
    pub(super) fn misfit(&self, asked: AskedFor, name: &str) -> Option<(&'static str, String)> {
        let photos = |message| Some(("photos", message));
        if asked.photo == Asks::No && !self.photos.is_empty() {
            return photos(format!("{name} does not ask for a photo. Remove it."));
        }
        if self.photos.len() > MOST {
            return photos(format!("{name} can have up to {MOST} photos."));
        }
        let named = |at: usize| self.photos[..at].iter().map(|p| &p.sha256);
        let again = |(at, photo): (usize, &NewPhoto)| named(at).any(|sha| *sha == photo.sha256);
        if self.photos.iter().enumerate().any(again) {
            return photos(format!("{name} has the same photo twice."));
        }
        (self.no_photo.is_some() && !self.is_missing(asked)).then(|| {
            (
                "no_photo",
                format!("{name} is not without a required photo."),
            )
        })
    }
}

/// Keeps what was taken for `line` and its `parts`, sold as `sold`.
pub(super) async fn save(
    line: &SaleLine,
    parts: &[SaleLinePart],
    sold: &Priced,
    sold_ms: i64,
) -> laravel::Result<Vec<ServicePhoto>> {
    let mut saved = save_for(line, None, &sold.taken, sold_ms).await?;
    for (part, sold) in parts.iter().zip(&sold.parts) {
        saved.extend(save_for(line, Some(part.id), &sold.taken, sold_ms).await?);
    }
    Ok(saved)
}

async fn save_for(
    line: &SaleLine,
    part: Option<Uuid>,
    taken: &Taken,
    sold_ms: i64,
) -> laravel::Result<Vec<ServicePhoto>> {
    let mut saved = Vec::with_capacity(taken.photos.len());
    for (position, photo) in (1..).zip(&taken.photos) {
        saved.push(
            create!(ServicePhoto {
                shop_id: line.shop_id,
                sale_id: line.sale_id,
                sale_line_id: line.id,
                sale_part_id: part,
                position: position,
                sha256: photo.sha256.clone(),
                taken_ms: sold_ms - photo.before_ms,
            })
            .await?,
        );
    }
    Ok(saved)
}
