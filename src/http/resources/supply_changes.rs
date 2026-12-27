//! What a save did to what a package leaves out, and to what a product comes in (027), in the words
//! of the change history: `Full: leaves out Ariel of Wash`, `Comes in: jug of 4,000 ml`.

use serde_json::{Map, Value};

use crate::models::package_part::listed;
use crate::support::numbers::grouped;

/// From the `left_out` of an entry of a package; None for anything else.
pub(super) fn left_out(change: &Value) -> Option<String> {
    let [from, to] = ["from", "to"].map(|at| change.get(at).and_then(Value::as_array));
    let (from, to) = (from?, to?);
    let only = |these: &[Value], those: &[Value]| -> Vec<String> {
        let new = these.iter().filter(|one| !those.contains(one));
        new.filter_map(of_part).collect()
    };
    let said = [
        ("leaves out", only(to, from)),
        ("no longer leaves out", only(from, to)),
    ];
    let said = said.iter().filter(|(_, what)| !what.is_empty());
    let said = said.map(|(does, what)| {
        let what: Vec<&str> = what.iter().map(String::as_str).collect();
        format!("{does} {}", listed(&what, "and"))
    });
    let package = change["package"].as_str()?;
    Some(format!(
        "{package}: {}",
        said.collect::<Vec<_>>().join("; ")
    ))
}

/// `Ariel of Wash`
fn of_part(out: &Value) -> Option<String> {
    let (product, part) = (out["product"].as_str()?, out["part"].as_str()?);
    Some(format!("{product} of {part}"))
}

/// From the `pack` of `data`: that of a new product, or a change of it.
pub(super) fn pack(data: &Map<String, Value>) -> Option<String> {
    let pack = data.get("pack")?;
    let unit = pack.get("unit").or(data.get("unit"));
    let unit = unit.and_then(Value::as_str).unwrap_or("units");
    let said = |pack: &Value| {
        let (name, units) = (pack["name"].as_str()?, pack["units"].as_u64()?);
        Some(format!("{name} of {} {unit}", grouped(units)))
    };
    let now = said(pack).or_else(|| said(&pack["to"]));
    let now = now.map(|now| format!("Comes in: {now}"));
    now.or_else(|| Some(format!("No longer comes in: {}", said(&pack["from"])?)))
}
