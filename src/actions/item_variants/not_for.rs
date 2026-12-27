//! Which add-ons are not for which values (025 research R4), from places to ids.

use std::collections::HashSet;

use laravel::str::Uuid;
use laravel::validation::InvalidInput;

use super::saving::Save;
use super::steps::{Step, Steps};
use super::wanted::{Wanted, WantedNotFor};
use super::{CHANGED, Row, Stored};
use crate::actions::add_on_sets::refused;
use crate::models::{AddOns, CatalogueItem, NotFor};

impl Save<'_> {
    /// The values that each add-on is not for. None when that was not sent, which keeps what is stored.
    pub(super) async fn not_for(
        &self,
        rows: &[Row],
        wanted: &Wanted,
        steps: &Steps,
        stored: &Stored,
    ) -> laravel::Result<Option<NotFor>> {
        let sent = wanted.not_for.as_deref();
        let sent = sent.map(|sent| sent_not_for(sent, stored)).transpose()?;
        // One that was left without a variant by itself does not stop what has nothing to do with it.
        if !wanted.as_stored || self.shared.add_ons.is_some() {
            self.refuse_never_offered(rows, steps, stored, sent.as_ref())
                .await?;
        }
        Ok(sent)
    }

    /// Refuses an add-on that no variant which is on would offer. `sent` is what each is not for; what
    /// the owner did not send is as `rows` have it.
    async fn refuse_never_offered(
        &self,
        rows: &[Row],
        steps: &Steps,
        stored: &Stored,
        sent: Option<&NotFor>,
    ) -> laravel::Result<()> {
        // The variants have the same add-ons.
        let now = rows.first().map(|(item, _)| item.id);
        let now = AddOns::present(now).await?.into_values().next();
        let (offered, not_for) = now.map(|set| (set.item_ids, set.not_for)).unzip();
        let not_for = sent.cloned().or(not_for).unwrap_or_default();
        let add_ons = match &self.shared.add_ons {
            Some(add_ons) => add_ons.clone(),
            None => self.shown(offered.unwrap_or_default()).await?,
        };
        let on = steps.rows.iter().filter(|step| step.on);
        let on: Vec<Vec<Uuid>> = on.map(|step| values_of(stored, step)).collect();
        let mut errors = InvalidInput::new();
        for (at, add_on) in add_ons.iter().enumerate() {
            let Some(not_for) = not_for.get(add_on) else {
                continue;
            };
            if on
                .iter()
                .all(|values| values.iter().any(|v| not_for.contains(v)))
            {
                errors.add(
                    format!("add_ons.{at}"),
                    "No variant would offer it. Remove it instead.",
                );
            }
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors.into())
        }
    }

    /// Those of `add_ons` that the form shows: a retired one is not there.
    async fn shown(&self, mut add_ons: Vec<Uuid>) -> laravel::Result<Vec<Uuid>> {
        let active = CatalogueItem::query()
            .filter(CatalogueItem::id.is_in(add_ons.iter().copied()))
            .filter(CatalogueItem::active.eq(true));
        let active: HashSet<Uuid> = active.get().await?.into_iter().map(|i| i.id).collect();
        add_ons.retain(|id| active.contains(id));
        Ok(add_ons)
    }
}

fn sent_not_for(sent: &[WantedNotFor], stored: &Stored) -> laravel::Result<NotFor> {
    let mut not_for = NotFor::new();
    for one in sent {
        let value = place(one).and_then(|(option, value)| stored.get(option)?.1.get(value));
        let Some(value) = value else {
            return Err(refused("add_ons", CHANGED));
        };
        let values = not_for.entry(one.add_on).or_default();
        if !values.contains(value) {
            values.push(*value);
        }
    }
    not_for
        .values_mut()
        .for_each(|values| values.sort_unstable());
    Ok(not_for)
}

fn values_of(stored: &Stored, step: &Step) -> Vec<Uuid> {
    let values = stored.iter().zip(&step.values);
    values.map(|((_, of), at)| of[*at]).collect()
}

/// From places from 1 to places from 0.
fn place(one: &WantedNotFor) -> Option<(usize, usize)> {
    let from_zero = |place: i64| usize::try_from(place.checked_sub(1)?).ok();
    Some((from_zero(one.option)?, from_zero(one.value)?))
}
