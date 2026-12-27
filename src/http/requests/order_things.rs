//! What a step takes by itself (028 contracts/attendant-api.md "Marks").

use crate::actions::Refusal;
use crate::actions::queue_steps::NamedThing;
use crate::models::MachineKind;
use crate::services::order_replay::Run;

/// A wash or a dry by its number, or a single item by its place in the first sale.
#[laravel::input]
pub struct ThingInput {
    run: Option<MachineKind>,
    #[validate(min_value(1))]
    no: Option<i64>,
    #[validate(min_value(1))]
    line: Option<i64>,
    #[validate(min_value(1))]
    part: Option<i64>,
    #[validate(min_value(1))]
    piece: Option<i64>,
}

pub fn named(things: Option<Vec<ThingInput>>) -> laravel::Result<Option<Vec<NamedThing>>> {
    let named = |things: Vec<ThingInput>| things.into_iter().map(ThingInput::named).collect();
    things.map(named).transpose()
}

impl ThingInput {
    fn named(self) -> laravel::Result<NamedThing> {
        match (self.run, self.no, self.line, self.piece) {
            (Some(kind), Some(no), None, None) => Ok(NamedThing::Run(Run { kind, no })),
            (None, None, Some(line), Some(piece)) => Ok(NamedThing::Item {
                line,
                part: self.part,
                piece,
            }),
            _ => Err(Refusal::invalid("things", "Say which items.")),
        }
    }
}
