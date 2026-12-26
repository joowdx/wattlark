//! What a sale still lacks of what its items ask for (021 FR-007, FR-011). A tablet decides the
//! same before it sells, from the examples in `tests/fixtures/sale_asks.json`.

use serde_json::{Value, json};

use super::sale_photos::{Taken, piece_name};
use super::sale_pricing::Priced;
use super::{Made, Refusal};
use crate::models::{AskedFor, Asks, CatalogueItem, HeldReason, NoPhoto};

/// One item of a sale that asks for itself: a line, or a part of a package.
#[derive(Clone, Copy, Debug)]
pub struct Sold {
    pub asked: AskedFor,
    pub photos: usize,
    pub no_photo: Option<NoPhoto>,
    /// The first single item without the photo that is required of each.
    missing: Option<i64>,
}

impl Sold {
    /// `pieces`: how many of it were sold.
    pub fn new(asked: AskedFor, pieces: i64, taken: &Taken) -> Self {
        Self {
            asked,
            photos: taken.photos.len(),
            no_photo: taken.no_photo,
            missing: taken.missing(asked, pieces),
        }
    }

    /// The first single item whose required photo is neither there nor left out for a reason.
    pub fn lacks_photo(&self) -> Option<i64> {
        self.missing.filter(|_| self.no_photo.is_none())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lack {
    /// The photo of single item `piece` of the item at this place.
    Photo { at: usize, piece: i64 },
    /// The one name of the sale.
    Name,
}

/// The photos that are missing, then the name.
pub fn lacking(sold: &[Sold], name: Option<&str>) -> Vec<Lack> {
    let photo = |(at, sold): (usize, &Sold)| {
        Some(Lack::Photo {
            at,
            piece: sold.lacks_photo()?,
        })
    };
    let mut lacks: Vec<Lack> = sold.iter().enumerate().filter_map(photo).collect();
    let needed = Asks::strictest(sold.iter().map(|s| s.asked.name)) == Asks::Required;
    if needed && name.is_none_or(|name| name.trim().is_empty()) {
        lacks.push(Lack::Name);
    }
    lacks
}

/// One line of a sale, or one part of a package, that asks for itself.
struct Asking<'a> {
    line_no: usize,
    part_no: Option<usize>,
    item: &'a CatalogueItem,
    pieces: i64,
    asked: AskedFor,
    taken: &'a Taken,
}

/// What asks in `lines`: a package leaves it to its parts.
fn asking(lines: &[Priced]) -> Vec<Asking<'_>> {
    let mut asking = Vec::with_capacity(lines.len());
    for (line_no, line) in (1..).zip(lines) {
        if line.parts.is_empty() {
            asking.push(Asking {
                line_no,
                part_no: None,
                item: &line.item,
                pieces: line.quantity,
                asked: line.asked,
                taken: &line.taken,
            });
        }
        asking.extend((1..).zip(&line.parts).map(|(part_no, part)| Asking {
            line_no,
            part_no: Some(part_no),
            item: &part.item,
            pieces: line.quantity * part.quantity,
            asked: part.asked,
            taken: &part.taken,
        }));
    }
    asking
}

impl Asking<'_> {
    /// Its place in the lines that were sent.
    fn field(&self) -> String {
        let line = format!("lines.{}", self.line_no - 1);
        match self.part_no {
            Some(part_no) => format!("{line}.parts.{}", part_no - 1),
            None => line,
        }
    }
}

/// Refuses a sale without what its items need. The owner may accept one that a tablet made so.
pub(super) fn check(lines: &[Priced], name: Option<&str>, made: &Made) -> laravel::Result<()> {
    if made.accepted_despite(HeldReason::CannotStore) {
        return Ok(());
    }
    let asking = asking(lines);
    let sold: Vec<Sold> = asking
        .iter()
        .map(|item| Sold::new(item.asked, item.pieces, item.taken))
        .collect();
    match lacking(&sold, name).first() {
        None => Ok(()),
        Some(Lack::Photo { at, piece }) => {
            let of = &asking[*at];
            let name = piece_name(&of.item.name, *piece, of.pieces);
            let message = format!("{name} needs a photo.");
            Err(Refusal::lacking("photo_needed", of.field(), message))
        }
        Some(Lack::Name) => Err(Refusal::lacking(
            "name_needed",
            "name",
            "Type the name on the bag.",
        )),
    }
}

/// For the change history: which lines and parts asked for the name. What they asked of photos is with
/// each of them.
pub(super) fn tell(lines: &[Priced]) -> Value {
    let row = |asking: Asking| {
        json!({
            "line_no": asking.line_no,
            "part_no": asking.part_no,
            "asks_name": asking.asked.name,
        })
    };
    asking(lines).into_iter().map(row).collect()
}
