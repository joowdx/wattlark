//! What a sale still lacks of what its items ask for (021 FR-007, FR-011). A tablet decides the
//! same before it sells, from the examples in `tests/fixtures/sale_asks.json`.

use serde_json::{Value, json};

use super::sale_photos::Taken;
use super::sale_pricing::Priced;
use super::{Made, Refusal};
use crate::models::{AskedFor, Asks, CatalogueItem, HeldReason, NoPhoto};

/// One item of a sale that asks for itself: a line, or a part of a package.
#[derive(Clone, Copy, Debug)]
pub struct Sold {
    pub asked: AskedFor,
    pub photos: usize,
    pub no_photo: Option<NoPhoto>,
}

impl Sold {
    pub fn new(asked: AskedFor, taken: &Taken) -> Self {
        Self {
            asked,
            photos: taken.photos.len(),
            no_photo: taken.no_photo,
        }
    }

    /// Its required photo is neither there nor left out for a reason.
    pub fn lacks_photo(&self) -> bool {
        self.asked.photo == Asks::Required && self.photos == 0 && self.no_photo.is_none()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lack {
    /// The photo of the item at this place.
    Photo { at: usize },
    /// The one name of the sale.
    Name,
}

/// The photos that are missing, then the name.
pub fn lacking(sold: &[Sold], name: Option<&str>) -> Vec<Lack> {
    let photos = sold.iter().enumerate().filter(|(_, s)| s.lacks_photo());
    let mut lacks: Vec<Lack> = photos.map(|(at, _)| Lack::Photo { at }).collect();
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
                asked: line.asked,
                taken: &line.taken,
            });
        }
        asking.extend((1..).zip(&line.parts).map(|(part_no, part)| Asking {
            line_no,
            part_no: Some(part_no),
            item: &part.item,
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
        .map(|item| Sold::new(item.asked, item.taken))
        .collect();
    match lacking(&sold, name).first() {
        None => Ok(()),
        Some(Lack::Photo { at }) => {
            let message = format!("{} needs a photo.", asking[*at].item.name);
            Err(Refusal::lacking(
                "photo_needed",
                asking[*at].field(),
                message,
            ))
        }
        Some(Lack::Name) => Err(Refusal::lacking(
            "name_needed",
            "name",
            "Type the name on the bag.",
        )),
    }
}

/// For the change history: what each line and part asked for, by its number.
pub(super) fn tell(lines: &[Priced]) -> Value {
    let row = |asking: Asking| {
        json!({
            "line_no": asking.line_no,
            "part_no": asking.part_no,
            "asks_photo": asking.asked.photo,
            "asks_name": asking.asked.name,
        })
    };
    asking(lines).into_iter().map(row).collect()
}
