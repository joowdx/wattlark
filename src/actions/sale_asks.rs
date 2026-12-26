//! What a sale still lacks of what its items ask for (021 FR-007, FR-011). A tablet decides the
//! same before it sells, from the examples in `tests/fixtures/sale_asks.json`.

use serde_json::{Value, json};

use super::sale_photos::{Taken, piece_name};
use super::sale_pricing::Priced;
use super::single_items::SingleItems;
use super::{Made, Refusal};
use crate::models::{Asks, CatalogueItem, HeldReason, NoPhoto};

/// One item of a sale that asks for itself, with what was taken with it: a line, or a part of a package.
#[derive(Clone, Copy, Debug)]
pub struct Sold {
    /// As the strictest of them asks.
    pub name: Asks,
    pub photos: usize,
    pub no_photo: Option<NoPhoto>,
    /// The first single item whose required photo is neither there nor left out for a reason.
    pub lacks_photo: Option<i64>,
}

impl Sold {
    pub fn new(of: &SingleItems, taken: &Taken) -> Self {
        let lacks = |piece: &i64| {
            of.photo_of(*piece) == Asks::Required
                && !taken.has(*piece)
                && !of.has_reason(*piece, taken.no_photo)
        };
        Self {
            name: of.name(),
            photos: taken.photos.len(),
            no_photo: taken.no_photo,
            lacks_photo: (1..=of.pieces).find(lacks),
        }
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
            piece: sold.lacks_photo?,
        })
    };
    let mut lacks: Vec<Lack> = sold.iter().enumerate().filter_map(photo).collect();
    let needed = Asks::strictest(sold.iter().map(|s| s.name)) == Asks::Required;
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
    of: SingleItems,
    taken: &'a Taken,
}

/// What asks in `lines`: a package leaves it to its parts, and to what was taken with it.
fn asking(lines: &[Priced]) -> Vec<Asking<'_>> {
    let mut asking = Vec::with_capacity(lines.len());
    for (line_no, line) in (1..).zip(lines) {
        if line.parts.is_empty() || !line.add_ons.is_empty() {
            asking.push(Asking {
                line_no,
                part_no: None,
                item: &line.item,
                of: line.single_items(),
                taken: &line.taken,
            });
        }
        asking.extend((1..).zip(&line.parts).map(|(part_no, part)| Asking {
            line_no,
            part_no: Some(part_no),
            item: &part.item,
            of: SingleItems::alone(part.asked, line.quantity * part.quantity),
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
        .map(|item| Sold::new(&item.of, item.taken))
        .collect();
    match lacking(&sold, name).first() {
        None => Ok(()),
        Some(Lack::Photo { at, piece }) => {
            let of = &asking[*at];
            let name = piece_name(&of.item.name, *piece, of.of.pieces);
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

/// For the change history: which lines, with what was taken with them, and which parts asked for the name. What they asked of photos is with
/// each of them.
pub(super) fn tell(lines: &[Priced]) -> Value {
    let row = |asking: Asking| {
        json!({
            "line_no": asking.line_no,
            "part_no": asking.part_no,
            "asks_name": asking.of.name(),
        })
    };
    asking(lines).into_iter().map(row).collect()
}
