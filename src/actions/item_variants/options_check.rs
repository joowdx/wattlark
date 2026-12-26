//! The rules of the options of an item and their values (025 data-model.md "Rules on save").

use std::collections::HashSet;

use laravel::str::Uuid;
use laravel::validation::InvalidInput;

use super::wanted::{Wanted, WantedOption};
use crate::models::Family;

const MOST_OPTIONS: usize = 3;
const MOST_VALUES: usize = 20;
const MOST_VARIANTS: usize = 100;
const NAME_LENGTH: usize = 20;
pub(super) const CHANGED: &str = "This item was changed meanwhile. Open it again.";

pub(super) fn check_options(family: Option<&Family>, wanted: &Wanted) -> InvalidInput {
    let mut errors = InvalidInput::new();
    let options = &wanted.options;
    if !(1..=MOST_OPTIONS).contains(&options.len()) {
        errors.add("variants.options", "An item has one to three options.");
        return errors;
    }
    let of_option = |id: Uuid| {
        let mut options = family?.options.iter();
        options.find(|option| option.option.id == id)
    };
    let names = options.iter().map(|option| option.name.as_str());
    check_names(
        names,
        |at| format!("variants.options.{at}.name"),
        &mut errors,
    );
    let mut ids = HashSet::new();
    for (at, option) in options.iter().enumerate() {
        if !(1..=MOST_VALUES).contains(&option.values.len()) {
            let field = format!("variants.options.{at}.values");
            errors.add(field, "Type 1 to 20 values.");
        }
        let field = |value| format!("variants.options.{at}.values.{value}.name");
        let names = option.values.iter().map(|value| value.name.as_str());
        check_names(names, field, &mut errors);

        let stored = option.id.and_then(of_option);
        let known = |id: Uuid| stored.is_some_and(|s| s.values.iter().any(|v| v.id == id));
        let mut values = option.values.iter().filter_map(|value| value.id);
        let fits = option
            .id
            .is_none_or(|id| stored.is_some() && ids.insert(id));
        if !fits || !values.all(|id| known(id) && ids.insert(id)) {
            errors.add("variants.options", CHANGED);
        }
    }
    errors
}

/// Each name that is empty, too long, or there before, whatever its capitals.
fn check_names<'a>(
    names: impl Iterator<Item = &'a str>,
    field: impl Fn(usize) -> String,
    errors: &mut InvalidInput,
) {
    let mut seen = HashSet::new();
    for (at, name) in names.map(str::trim).enumerate() {
        if !(1..=NAME_LENGTH).contains(&name.chars().count()) {
            errors.add(field(at), "Type a name of 1 to 20 characters.");
        } else if !seen.insert(name.to_lowercase()) {
            errors.add(field(at), format!("{name} is there twice."));
        }
    }
}

/// The places of the values of every combination, in the order of the owner.
pub(super) fn combinations(options: &[WantedOption]) -> Result<Vec<Vec<usize>>, InvalidInput> {
    let many: usize = options.iter().map(|option| option.values.len()).product();
    if many > MOST_VARIANTS {
        return Err(wrong(
            "variants.options",
            format!("That makes {many} variants. At most {MOST_VARIANTS} are possible."),
        ));
    }
    let mut all = vec![Vec::new()];
    for option in options {
        let with = |places: &Vec<usize>| {
            let places = places.clone();
            (0..option.values.len()).map(move |place| [&places[..], &[place]].concat())
        };
        all = all.iter().flat_map(with).collect();
    }
    Ok(all)
}

pub(super) fn wrong(field: &str, message: impl Into<String>) -> InvalidInput {
    let mut errors = InvalidInput::new();
    errors.add(field, message.into());
    errors
}
