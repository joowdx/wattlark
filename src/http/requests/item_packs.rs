//! What a product comes in (027 US6), as the forms of an item send it.

use crate::actions::item_packs::WantedPack;

#[laravel::input]
#[derive(Clone)]
pub struct PackInput {
    /// None while it is empty in the form.
    pub name: Option<String>,
    /// Out of range when it cannot be read; the action says so beside the field.
    #[validate(invalid = "Type a name and how many it holds.")]
    pub units: Option<i64>,
}

impl From<PackInput> for WantedPack {
    fn from(sent: PackInput) -> Self {
        Self {
            name: sent.name.unwrap_or_default(),
            units: sent.units,
        }
    }
}
