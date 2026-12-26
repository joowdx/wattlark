//! Which add-ons are not for which values (025 research R4), from places to ids.

use laravel::validation::InvalidInput;

use super::Stored;
use super::saving::Save;
use super::steps::Steps;
use super::wanted::{Wanted, WantedNotFor};
use crate::actions::add_on_sets::refused;
use crate::models::NotFor;

impl Save<'_> {
    /// None when it was not sent, which keeps what is stored.
    pub(super) fn not_for(
        &self,
        wanted: &Wanted,
        steps: &Steps,
        stored: &Stored,
    ) -> laravel::Result<Option<NotFor>> {
        let Some(sent) = &wanted.not_for else {
            return Ok(None);
        };
        let mut not_for = NotFor::new();
        for one in sent {
            let value = place(one).and_then(|(option, value)| stored.get(option)?.1.get(value));
            let Some(value) = value else {
                return Err(refused(
                    "add_ons",
                    "This item was changed meanwhile. Open it again.",
                ));
            };
            let values = not_for.entry(one.add_on).or_default();
            if !values.contains(value) {
                values.push(*value);
            }
        }
        not_for
            .values_mut()
            .for_each(|values| values.sort_unstable());

        let mut errors = InvalidInput::new();
        for (at, id) in self.shared.add_ons.iter().flatten().enumerate() {
            let refuses = |values: &[usize]| {
                let of = sent
                    .iter()
                    .filter(|one| one.add_on == *id)
                    .filter_map(place);
                of.into_iter()
                    .any(|(option, value)| values.get(option) == Some(&value))
            };
            let mut on = steps.rows.iter().filter(|step| step.on);
            if on.all(|step| refuses(&step.values)) {
                errors.add(
                    format!("add_ons.{at}"),
                    "No variant would offer it. Remove it instead.",
                );
            }
        }
        if errors.is_empty() {
            Ok(Some(not_for))
        } else {
            Err(errors.into())
        }
    }
}

/// From places from 1 to places from 0.
fn place(one: &WantedNotFor) -> Option<(usize, usize)> {
    let from_zero = |place: i64| usize::try_from(place.checked_sub(1)?).ok();
    Some((from_zero(one.option)?, from_zero(one.value)?))
}
