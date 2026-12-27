use super::{OrderNow, Piece, Stage, Thing};
use crate::models::SoldItem;

impl OrderNow {
    /// Whether the photos of number `piece` of `item` can still be changed.
    pub fn takes_photos_of(&self, item: &SoldItem, piece: i64) -> bool {
        if item.kind.machine().is_some() {
            return self.laundry_photos_open();
        }
        self.photos_open(Piece {
            line: item.line_id,
            part: item.part_id,
            no: piece,
        })
    }

    /// Whether the photos of the laundry can still be changed: until its work starts (021 AS4-15).
    pub fn laundry_photos_open(&self) -> bool {
        let laundry = self.laundry.as_ref();
        laundry.is_some_and(|part| part.stage != Stage::Released)
            && self.runs.iter().all(|run| run.put_in.is_none())
    }

    /// Whether the photos of one single item can still be changed: while it is at the first step of each
    /// queue it is in (028 research R5).
    pub fn photos_open(&self, piece: Piece) -> bool {
        let queues = self.queues.iter();
        let mut of = queues.flat_map(|part| part.things.iter().filter(move |t| t.piece == piece));
        self.is_here(Thing::Piece(piece)) && of.all(|t| t.is_first)
    }
}
