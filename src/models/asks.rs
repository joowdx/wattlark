use laravel::prelude::*;
use laravel::str::Uuid;
use serde::{Deserialize, Serialize};

use crate::models::ItemKind;

/// Whether an item asks for something when it is sold, from the least strict to the strictest (021).
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, Enum,
)]
#[serde(rename_all = "snake_case")]
pub enum Asks {
    #[default]
    No,
    Optional,
    Required,
}

impl Asks {
    /// What counts for a whole sale: the strictest choice among its items (FR-011).
    pub fn strictest(all: impl IntoIterator<Item = Self>) -> Self {
        all.into_iter().max().unwrap_or(Self::No)
    }
}

/// The settings of an item for its sales and the queue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AskedFor {
    pub photo: Asks,
    pub name: Asks,
    pub tracked: bool,
    /// As it is stored: read with `queue::followed_in` (028).
    pub queue: Option<Uuid>,
}

impl AskedFor {
    pub const NOTHING: Self = Self {
        photo: Asks::No,
        name: Asks::No,
        tracked: false,
        queue: None,
    };

    /// What a new item of `kind` starts with (FR-002).
    pub fn start(kind: ItemKind) -> Self {
        let name = match kind.machine() {
            Some(_) => Asks::Optional,
            None => Asks::No,
        };
        Self {
            photo: Asks::No,
            name,
            tracked: false,
            queue: None,
        }
    }
}

/// Why a sold item has no photo although it asked for one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum NoPhoto {
    /// The tablet's camera did not work.
    Camera,
    /// The tablet had no space left.
    Space,
    /// The owner left it out at the Counter.
    Skipped,
}
