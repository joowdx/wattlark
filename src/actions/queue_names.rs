//! What a queue and its steps may be called (028 data-model.md "Rules on save").

use laravel::str::Uuid;

use super::Refusal;
use crate::models::OwnQueue;

const LONGEST: usize = 20;
/// Steps between the first one and Ready.
const MOST_OWN: usize = 5;

/// The name that a step gets; without an id it is a new one.
#[derive(Clone, Debug)]
pub struct NewStepName {
    pub id: Option<Uuid>,
    pub name: String,
}

/// `sent` without the spaces around it, when no other queue of `there` has it. `own` is the queue
/// that gets it.
pub(super) fn of_queue(
    sent: &str,
    there: &[OwnQueue],
    own: Option<Uuid>,
) -> laravel::Result<String> {
    let name = fitting("name", sent)?;
    let others = there.iter().filter(|q| Some(q.queue.id) != own);
    let mut taken = others.map(|q| q.queue.name.as_str()).chain(["Laundry"]);
    if taken.any(|other| alike(other, &name)) {
        let message = format!("There is a queue {name} already.");
        return Err(Refusal::lacking("name_taken", "name", message));
    }
    Ok(name)
}

/// The names of the steps of one queue, without the spaces around them.
pub(super) fn of_steps(sent: &[NewStepName]) -> laravel::Result<Vec<String>> {
    if sent.is_empty() {
        return Err(Refusal::lacking(
            "invalid",
            "steps",
            "A queue needs a first step.",
        ));
    }
    if sent.len() > 1 + MOST_OWN {
        let message = format!("A queue can have up to {MOST_OWN} steps after the first.");
        return Err(Refusal::lacking("invalid", "steps", message));
    }
    let mut names: Vec<String> = Vec::with_capacity(sent.len());
    for (i, step) in sent.iter().enumerate() {
        let field = format!("steps.{i}.name");
        let name = fitting(&field, &step.name)?;
        let fixed = ["Ready", "Released"];
        if fixed.iter().any(|other| alike(other, &name)) || names.iter().any(|n| alike(n, &name)) {
            let message = format!("There is a step {name} already.");
            return Err(Refusal::lacking("name_taken", field, message));
        }
        names.push(name);
    }
    Ok(names)
}

fn fitting(field: &str, sent: &str) -> laravel::Result<String> {
    let name = sent.trim();
    let message = match name.chars().count() {
        0 => "Type a name.".to_owned(),
        long if long > LONGEST => format!("Keep the name to {LONGEST} characters."),
        _ => return Ok(name.to_owned()),
    };
    Err(Refusal::lacking("invalid", field.to_owned(), message))
}

/// Capitals make no difference.
fn alike(one: &str, other: &str) -> bool {
    one.to_lowercase() == other.to_lowercase()
}
