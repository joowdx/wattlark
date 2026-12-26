//! `POST /held/{phone_record}/decision`: the owner accepts or refuses a held record, and
//! with it, when they say so, what belongs to it (013 AS6-4).

use laravel::inertia;
use laravel::prelude::*;

use crate::actions::Refusal;
use crate::actions::phone_records::{OwnersAnswer, decide};
use crate::http::requests::held_records::StoreHeldDecision;
use crate::http::requests::records::read_back;
use crate::models::{HeldOutcome, PhoneRecord, User};
use crate::services::{Clock, held_records};
use crate::support::on_heap;

pub async fn store(
    Authenticated(user): Authenticated<User>,
    record: PhoneRecord,
    clock: Inject<dyn Clock>,
    Valid(input): Valid<StoreHeldDecision>,
) -> laravel::Result<Redirect> {
    let open = if input.with_waiting {
        held_records::undecided(record.shop_id).await?
    } else {
        Vec::new()
    };
    let outcome = input.outcome;
    let mut answer = OwnersAnswer {
        outcome,
        reason: input.reason,
        anyway: input.anyway,
    };
    let work = read_back(&record.payload).await?;
    on_heap(|| decide(&user, &record, work, &answer, clock.wall_ms())).await?;

    // The owner was told only of the first one's other problem.
    answer.anyway = false;
    let (mut decided, mut left) = (1, 0);
    for waiting in held_records::waiting_on(&record, &open) {
        let work = read_back(&waiting.payload).await?;
        match on_heap(|| decide(&user, waiting, work, &answer, clock.wall_ms())).await {
            Ok(_) => decided += 1,
            Err(error) if error.downcast_ref::<Refusal>().is_some() => left += 1,
            Err(error) => return Err(error),
        }
    }
    inertia::flash("success", done(outcome, decided, left))?;
    Ok(Redirect::back())
}

fn done(outcome: HeldOutcome, decided: usize, left: usize) -> String {
    let done = match (outcome, decided) {
        (HeldOutcome::Accept, 1) => "Accepted. It counts from now on.".to_owned(),
        (HeldOutcome::Accept, n) => format!("Accepted {n} records. They count from now on."),
        (HeldOutcome::Refuse, 1) => "Refused. It counts in no total.".to_owned(),
        (HeldOutcome::Refuse, n) => format!("Refused {n} records. They count in no total."),
    };
    match left {
        0 => done,
        1 => format!("{done} 1 more could not be stored and still waits."),
        n => format!("{done} {n} more could not be stored and still wait."),
    }
}
