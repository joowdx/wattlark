//! What a sale still lacks of what its items ask for (021 FR-007, FR-011). A tablet decides the
//! same before it sells, from the examples in `tests/fixtures/sale_asks.json`.

use serde_json::{Value, json};

use super::sale_pricing::Priced;
use crate::models::{AskedFor, Asks, NoPhoto};

/// One item of a sale that asks for itself: a line, or a part of a package.
#[derive(Clone, Copy, Debug)]
pub struct Sold {
    pub asked: AskedFor,
    pub photos: usize,
    pub no_photo: Option<NoPhoto>,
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
    let without =
        |s: &Sold| s.asked.photo == Asks::Required && s.photos == 0 && s.no_photo.is_none();
    let photos = sold.iter().enumerate().filter(|(_, s)| without(s));
    let mut lacks: Vec<Lack> = photos.map(|(at, _)| Lack::Photo { at }).collect();
    let needed = Asks::strictest(sold.iter().map(|s| s.asked.name)) == Asks::Required;
    if needed && name.is_none_or(|name| name.trim().is_empty()) {
        lacks.push(Lack::Name);
    }
    lacks
}

/// What asks in `lines`: a package leaves it to its parts.
pub(super) fn sold(lines: &[Priced]) -> Vec<Sold> {
    let asked = |line: &Priced| match line.parts.as_slice() {
        [] => vec![line.asked],
        parts => parts.iter().map(|part| part.asked).collect(),
    };
    let sold = |asked| Sold {
        asked,
        photos: 0,
        no_photo: None,
    };
    lines.iter().flat_map(asked).map(sold).collect()
}

/// For the change history: what each line and part asked for, by its number.
pub(super) fn tell(lines: &[Priced]) -> Value {
    let row = |line: usize, part: Option<usize>, asked: AskedFor| {
        json!({
            "line_no": line,
            "part_no": part,
            "asks_photo": asked.photo,
            "asks_name": asked.name,
        })
    };
    let rows = (1..)
        .zip(lines)
        .flat_map(|(no, line)| match line.parts.as_slice() {
            [] => vec![row(no, None, line.asked)],
            parts => (1..)
                .zip(parts)
                .map(|(part, sold)| row(no, Some(part), sold.asked))
                .collect(),
        });
    rows.collect()
}
