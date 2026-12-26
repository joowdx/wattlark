//! What is asked of each single item of a line, or of a part of a package: by the item itself and by
//! what was taken with it (024 research R4). The app works out the same (`Asks.kt`), from the examples
//! in `tests/fixtures/sale_asks.json`.

use crate::models::{AskedFor, Asks, NoPhoto};

/// `pieces` of one item, with what was taken with them. For the add-ons of a package itself, one
/// single item is one package.
#[derive(Clone, Debug)]
pub struct SingleItems {
    /// By the item itself.
    pub asked: AskedFor,
    pub pieces: i64,
    pub add_ons: Vec<AskingAddOn>,
}

/// What an add-on asks of the single item that it was taken with.
#[derive(Clone, Copy, Debug)]
pub struct AskingAddOn {
    /// From 1.
    pub piece: i64,
    pub asked: AskedFor,
    /// Why the photo is missing that this requires and the item itself does not.
    pub no_photo: Option<NoPhoto>,
}

impl SingleItems {
    pub fn alone(asked: AskedFor, pieces: i64) -> Self {
        Self {
            asked,
            pieces,
            add_ons: Vec::new(),
        }
    }

    /// Whether single item number `piece` asks for photos: as the strictest does.
    pub fn photo_of(&self, piece: i64) -> Asks {
        let add_ons = self.of(piece).map(|add_on| add_on.asked.photo);
        Asks::strictest(add_ons.chain([self.asked.photo]))
    }

    /// Whether they ask for the name of the sale: as the strictest does.
    pub fn name(&self) -> Asks {
        let add_ons = self.add_ons.iter().map(|add_on| add_on.asked.name);
        Asks::strictest(add_ons.chain([self.asked.name]))
    }

    /// Whether any of them asks for photos.
    pub fn any_photo(&self) -> bool {
        (1..=self.pieces).any(|piece| self.photo_of(piece) != Asks::No)
    }

    /// Whether a reason was given for the missing photo of single item number `piece`: by the item
    /// itself (`own`) when that requires it, else by each add-on that does.
    pub fn has_reason(&self, piece: i64, own: Option<NoPhoto>) -> bool {
        if self.asked.photo == Asks::Required {
            return own.is_some();
        }
        let mut requiring = self
            .of(piece)
            .filter(|add_on| add_on.asked.photo == Asks::Required);
        requiring.all(|add_on| add_on.no_photo.is_some())
    }

    fn of(&self, piece: i64) -> impl Iterator<Item = &AskingAddOn> {
        self.add_ons.iter().filter(move |a| a.piece == piece)
    }
}
