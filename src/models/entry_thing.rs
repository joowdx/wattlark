use std::collections::HashMap;

use laravel::model::model;
use laravel::str::Uuid;

use crate::models::MachineKind;

/// One thing that a mark takes: a wash or a dry, or a single item of a line or of its part (028). Its
/// key is the mark with the number. A mark from before 028 has none, and takes all it can.
#[model]
pub struct EntryThing {
    #[key]
    pub entry_id: Uuid,
    /// From 1.
    pub no: i64,
    pub shop_id: Uuid,
    pub run_kind: Option<MachineKind>,
    pub run_no: Option<i64>,
    pub sale_line_id: Option<Uuid>,
    /// For something in a package.
    pub sale_part_id: Option<Uuid>,
    /// The single item of the line or part, from 1.
    pub piece: Option<i64>,
}

impl EntryThing {
    /// Those of each of the marks `entries`, in their order.
    pub async fn of(
        entries: impl IntoIterator<Item = Uuid>,
    ) -> laravel::Result<HashMap<Uuid, Vec<Self>>> {
        let things = Self::query()
            .filter(Self::entry_id.is_in(entries))
            .order_by(Self::no);
        Ok(Self::by_entry(things.get().await?))
    }

    /// `things`, those of each mark together.
    pub fn by_entry(things: Vec<Self>) -> HashMap<Uuid, Vec<Self>> {
        let mut of_entry: HashMap<Uuid, Vec<Self>> = HashMap::new();
        for thing in things {
            of_entry.entry(thing.entry_id).or_default().push(thing);
        }
        of_entry
    }
}
