//! The photos a sale has for what its items ask for (021 FR-007, FR-016): what the seller took, whether
//! an item can have it, and its rows. The files arrive on their own (`service_photos`).

use std::collections::{BTreeMap, HashMap};

use laravel::model::create;
use laravel::str::Uuid;

use super::sale_pricing::Priced;
use super::single_items::SingleItems;
use crate::models::{AskedFor, Asks, NoPhoto, SaleLine, SaleLinePart, ServicePhoto, SoldItem};

/// The most photos of one single item.
pub(super) const MOST: usize = 5;

/// What the seller took for one line or for one item in a package, of which there may be more than one
/// to do: `pieces` in all.
#[derive(Clone, Debug, Default)]
pub struct Taken {
    /// In the order taken.
    pub photos: Vec<NewPhoto>,
    /// Why a required photo is missing.
    pub no_photo: Option<NoPhoto>,
}

#[derive(Clone, Debug)]
pub struct NewPhoto {
    /// The single item it shows, from 1.
    pub piece: i64,
    pub sha256: String,
    /// How long before the sale it was taken.
    pub before_ms: i64,
}

impl Taken {
    /// What counts for an item that asked for this: the page may have shown "Skip photo" from before
    /// the owner changed the item.
    pub(super) fn for_asked(&self, asked: AskedFor, pieces: i64) -> Self {
        let mut taken = self.clone();
        if taken.no_photo == Some(NoPhoto::Skipped) && self.missing(asked, pieces).is_none() {
            taken.no_photo = None;
        }
        taken
    }

    /// Whether single item number `piece` has a photo.
    pub(super) fn has(&self, piece: i64) -> bool {
        self.photos.iter().any(|photo| photo.piece == piece)
    }

    /// The first single item without the photo that is required of each.
    fn missing(&self, asked: AskedFor, pieces: i64) -> Option<i64> {
        let required = asked.photo == Asks::Required;
        (1..=pieces).find(|piece| required && !self.has(*piece))
    }

    /// The field and the message when the single items `of` something called `name` cannot have it.
    pub(super) fn misfit(&self, of: &SingleItems, name: &str) -> Option<(&'static str, String)> {
        let photos = |message| Some(("photos", message));
        if !of.any_photo() && !self.photos.is_empty() {
            return photos(format!("{name} does not ask for a photo. Remove it."));
        }
        let mut of_piece: HashMap<i64, Vec<&str>> = HashMap::new();
        for photo in &self.photos {
            if !(1..=of.pieces).contains(&photo.piece) {
                return photos(format!("There is no {name} {}.", photo.piece));
            }
            let name = piece_name(name, photo.piece, of.pieces);
            if of.photo_of(photo.piece) == Asks::No {
                return photos(format!("{name} does not ask for a photo. Remove it."));
            }
            let same = of_piece.entry(photo.piece).or_default();
            if same.contains(&photo.sha256.as_str()) {
                return photos(format!("{name} has the same photo twice."));
            }
            same.push(&photo.sha256);
            if same.len() > MOST {
                return photos(format!("{name} can have up to {MOST} photos."));
            }
        }
        (self.no_photo.is_some() && self.missing(of.asked, of.pieces).is_none()).then(|| {
            (
                "no_photo",
                format!("{name} is not without a required photo."),
            )
        })
    }
}

/// What a single item is called: by its number only where there is more than one.
pub fn piece_name(name: &str, piece: i64, pieces: i64) -> String {
    match pieces {
        1 => name.to_owned(),
        _ => format!("{name} {piece}"),
    }
}

/// What single item number `piece` of `item` is called in the order of `bought`: numbered through all the
/// lines and packages of one name that the same thing was sold in, as the opened order does.
pub fn single_name(bought: &[SoldItem], item: &SoldItem, piece: i64) -> String {
    let of = |item: &SoldItem| {
        let package = item.package.as_ref().map(|package| package.name.clone());
        (item.kind, item.name.clone(), package)
    };
    let same: Vec<&SoldItem> = bought
        .iter()
        .filter(|i| i.taken_with.is_none() && of(i) == of(item))
        .collect();
    let place = |i: &SoldItem| (i.line_no, i.part_no);
    let before = same.iter().filter(|i| place(i) < place(item));
    let before: i64 = before.map(|i| i.quantity).sum();
    let all = same.iter().map(|i| i.quantity).sum();
    piece_name(&item.name, before + piece, all)
}

/// What the single item is called that `add_on` was taken with in the order of `bought`, numbered through
/// the lines of that item (024).
pub fn name_of_taken_with(bought: &[SoldItem], add_on: &SoldItem) -> Option<String> {
    let with = add_on.taken_with.as_ref()?;
    let mut lines = BTreeMap::new();
    for item in bought.iter().filter(|i| i.taken_with.is_none()) {
        let (id, quantity) = match &item.package {
            Some(package) => (package.item_id, package.quantity),
            None => (item.item_id, item.quantity),
        };
        if id == with.item_id {
            lines.insert(item.line_no, quantity);
        }
    }
    let before: i64 = lines.range(..add_on.line_no).map(|(_, n)| n).sum();
    let all = lines.values().sum();
    Some(piece_name(&with.name, before + with.piece, all))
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
    let mut photos: Vec<&NewPhoto> = taken.photos.iter().collect();
    photos.sort_by_key(|photo| photo.piece);
    let mut saved = Vec::with_capacity(photos.len());
    let mut positions: HashMap<i64, i64> = HashMap::new();
    for photo in photos {
        let position = positions.entry(photo.piece).or_default();
        *position += 1;
        saved.push(
            create!(ServicePhoto {
                shop_id: line.shop_id,
                sale_id: line.sale_id,
                sale_line_id: line.id,
                sale_part_id: part,
                piece: photo.piece,
                position: *position,
                sha256: photo.sha256.clone(),
                taken_ms: sold_ms - photo.before_ms,
            })
            .await?,
        );
    }
    Ok(saved)
}
