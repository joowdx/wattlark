//! One person of the shop chosen in a `GET` filter.

use laravel::str::Uuid;

use crate::models::User;

pub const REFUSED: &str = "Choose someone who works in this shop.";

/// `Some(None)` when left blank, `Some(id)` for one of `people`, `None` otherwise.
pub fn chosen(typed: Option<&str>, people: &[User]) -> Option<Option<Uuid>> {
    let Some(typed) = typed.map(str::trim).filter(|t| !t.is_empty()) else {
        return Some(None);
    };
    let id: Uuid = typed.parse().ok()?;
    people.iter().any(|u| u.id == id).then_some(Some(id))
}
