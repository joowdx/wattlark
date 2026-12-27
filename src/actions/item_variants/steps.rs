//! From the rows of an item now and what the owner wants to what happens to each row (025 research
//! R6, R7), or to what is wrong with it. Nothing here reads or writes the store.

use std::collections::{HashMap, HashSet};

use laravel::str::Uuid;
use laravel::validation::InvalidInput;

use super::CHANGED;
use super::options_check::{check_options, combinations, wrong};
use super::wanted::{Wanted, WantedOption, WantedVariant};
use crate::models::Family;

/// A row that the item has now.
#[derive(Clone, Debug)]
pub struct Present {
    pub item: Uuid,
    /// The names of its values: `Red, 10 m`; the name of an item without variants.
    pub label: String,
    pub values: Vec<Uuid>,
    pub was_sold: bool,
    /// It is in a package, or another item offers or uses it.
    pub has_places: bool,
    /// Who uses it, in words: `Wash uses Linen Spray, 100 ml`.
    pub used: Option<String>,
}

/// One combination that has a row, or gets one.
#[derive(Clone, Debug)]
pub struct Step {
    /// The place of its value of each option, from 0.
    pub values: Vec<usize>,
    /// Its place in the list that was sent, from 0.
    pub at: Option<usize>,
    /// None for a new row.
    pub item: Option<Uuid>,
    pub on: bool,
    /// None when the owner did not name it, which leaves the rest of the row alone.
    pub wanted: Option<WantedVariant>,
}

#[derive(Debug, Default)]
pub struct Steps {
    pub rows: Vec<Step>,
    pub dropped: Vec<Uuid>,
}

/// `present` in the order of the owner; only what is `sold` has prices. Everything wrong of one sort
/// is told at once.
pub fn steps(
    family: Option<&Family>,
    present: &[Present],
    wanted: &Wanted,
    sold: bool,
) -> Result<Steps, InvalidInput> {
    told(check_options(family, wanted))?;
    let combinations = combinations(&wanted.options)?;
    let (kept, dropped) = keep(family, present, wanted)?;
    let variants = by_place(wanted, &combinations)?;

    let mut errors = InvalidInput::new();
    let mut rows = Vec::new();
    for values in combinations {
        let found = variants.get(&values).copied();
        let on = found.is_some_and(|(_, variant)| variant.on);
        let item = kept.get(&values).copied();
        if let Some((at, variant)) = found {
            let priced = variant.price_minor.is_some_and(|price| price > 0);
            if sold && !priced && (on || variant.price_minor.is_some()) {
                errors.add(
                    format!("variants.variants.{at}.price_minor"),
                    "Type a price, or turn it off.",
                );
            }
        }
        if on || item.is_some() {
            rows.push(Step {
                values,
                at: found.map(|(at, _)| at),
                item,
                on,
                wanted: found.map(|(_, variant)| variant.clone()),
            });
        }
    }
    if !rows.iter().any(|row| row.on) {
        errors.add(
            "variants.variants",
            "Leave at least one variant on. To stop selling all, retire the item.",
        );
    }
    told(errors)?;
    Ok(Steps { rows, dropped })
}

/// The row that stays when the variants are turned off; the others are dropped.
pub fn without_variants(present: &[Present]) -> Result<Steps, InvalidInput> {
    refuse_in_use("variants", present.iter())?;
    let mut items = present.iter().map(|row| row.item);
    let first = items.next().map(|item| Step {
        values: Vec::new(),
        at: None,
        item: Some(item),
        on: true,
        wanted: None,
    });
    Ok(Steps {
        rows: first.into_iter().collect(),
        dropped: items.collect(),
    })
}

type Kept = HashMap<Vec<usize>, Uuid>;

/// Which combination each present row becomes, and the rows that go.
fn keep(
    family: Option<&Family>,
    present: &[Present],
    wanted: &Wanted,
) -> Result<(Kept, Vec<Uuid>), InvalidInput> {
    refuse_removed(family, present, wanted)?;
    let in_use = present.iter().any(|row| row.was_sold || row.has_places);
    let named = places_of_new(wanted);
    if named.is_none() && in_use {
        return Err(wrong(
            "variants.present",
            "Say which one it has been until now.",
        ));
    }
    let mut kept = Kept::new();
    let mut dropped = Vec::new();
    for row in present {
        let values = named.as_ref().and_then(|named| places(row, wanted, named));
        match values {
            // The first row of a combination stays.
            Some(values) if !kept.contains_key(&values) => {
                kept.insert(values, row.item);
            }
            _ => dropped.push(row.item),
        }
    }
    Ok((kept, dropped))
}

/// For each new option, the place of the value that the present rows have; None when one is not
/// said.
fn places_of_new(wanted: &Wanted) -> Option<Vec<usize>> {
    let new = wanted.options.iter().filter(|option| option.id.is_none());
    let said = |(at, option): (usize, &WantedOption)| {
        let place = from_zero((*wanted.present.get(at)?)?)?;
        (place < option.values.len()).then_some(place)
    };
    new.enumerate().map(said).collect()
}

fn places(row: &Present, wanted: &Wanted, named: &[usize]) -> Option<Vec<usize>> {
    let mut named = named.iter().copied();
    let place = |option: &WantedOption| match option.id {
        None => named.next(),
        Some(_) => {
            let mut values = option.values.iter();
            values.position(|value| value.id.is_some_and(|id| row.values.contains(&id)))
        }
    };
    wanted.options.iter().map(place).collect()
}

/// An option or a value goes only while no variant with it was sold or is used.
fn refuse_removed(
    family: Option<&Family>,
    present: &[Present],
    wanted: &Wanted,
) -> Result<(), InvalidInput> {
    for stored in family.into_iter().flat_map(|family| &family.options) {
        let mut options = wanted.options.iter();
        let Some(at) = options.position(|option| option.id == Some(stored.option.id)) else {
            refuse_in_use("variants.options", present.iter())?;
            continue;
        };
        let stays = |id: Uuid| {
            let mut values = wanted.options[at].values.iter();
            values.any(|value| value.id == Some(id))
        };
        for value in stored.values.iter().filter(|value| !stays(value.id)) {
            let with = present.iter().filter(|row| row.values.contains(&value.id));
            refuse_in_use(&format!("variants.options.{at}.values"), with)?;
        }
    }
    Ok(())
}

fn refuse_in_use<'a>(
    field: &str,
    mut rows: impl Iterator<Item = &'a Present>,
) -> Result<(), InvalidInput> {
    let said = |row: &Present| match &row.used {
        _ if row.was_sold => Some(format!(
            "{} was sold already. Retire it instead.",
            row.label
        )),
        Some(used) => Some(format!("{used}. Take it out there first.")),
        None => None,
    };
    rows.find_map(said)
        .map_or(Ok(()), |message| Err(wrong(field, message)))
}

type ByPlace<'a> = HashMap<Vec<usize>, (usize, &'a WantedVariant)>;

/// What is wanted of each combination, with its place in the list that was sent.
fn by_place<'a>(
    wanted: &'a Wanted,
    combinations: &[Vec<usize>],
) -> Result<ByPlace<'a>, InvalidInput> {
    let mut by_place = ByPlace::new();
    let known: HashSet<&Vec<usize>> = combinations.iter().collect();
    for (at, variant) in wanted.variants.iter().enumerate() {
        let places = variant.values.iter().map(|place| from_zero(*place));
        let places = places.collect::<Option<Vec<usize>>>();
        let Some(places) = places.filter(|places| known.contains(places)) else {
            return Err(wrong("variants.variants", CHANGED));
        };
        by_place.entry(places).or_insert((at, variant));
    }
    Ok(by_place)
}

fn from_zero(place: i64) -> Option<usize> {
    usize::try_from(place.checked_sub(1)?).ok()
}

fn told(errors: InvalidInput) -> Result<(), InvalidInput> {
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}
