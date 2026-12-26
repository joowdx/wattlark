//! The rows of a shop of today as a version before 022 had them, under the names of then.

use std::collections::BTreeMap;

/// The table of today that has the rows of `table`.
pub fn table(table: &str) -> &str {
    match table {
        "devices" => "meters",
        "machine_devices" => "machine_channels",
        same => same,
    }
}

/// What the row of today has for `column` of `table`.
pub fn value(table: &str, column: &str) -> String {
    match (table, column) {
        ("events", "device_id") => "meter_id".to_owned(),
        // A plug had one load: what belongs to a channel now was the plug's.
        (_, "device_id") => {
            "(SELECT c.meter_id FROM new.meter_channels c WHERE c.id = channel_id)".to_owned()
        }
        ("devices", "driver") => then(
            "driver",
            &[("tapo", "tapo.p110m"), ("simulated", "fake.plug")],
        ),
        // Some plugs never told their model.
        ("devices", "model") => "CASE WHEN enabled THEN model END".to_owned(),
        ("events", "kind") => then(
            "kind",
            &[
                ("meter_restarted", "plug_restarted"),
                ("wrong_meter", "wrong_device"),
                ("meter_disabled", "device_disabled"),
                ("meter_enabled", "device_enabled"),
            ],
        ),
        ("events", "cause") => then(
            "cause",
            &[
                ("meter_unreachable", "plug_unreachable"),
                ("meter_error", "plug_error"),
                ("meter_restarted", "plug_restarted"),
            ],
        ),
        ("cycles", "incomplete_reason") => {
            then("incomplete_reason", &[("meter_changed", "plug_changed")])
        }
        _ => column.to_owned(),
    }
}

/// `column` with each value of today as it was.
fn then(column: &str, names: &[(&str, &str)]) -> String {
    let names: BTreeMap<_, _> = names.iter().copied().collect();
    let cases = names
        .iter()
        .map(|(now, was)| format!(" WHEN '{now}' THEN '{was}'"));
    format!(
        "CASE {column}{} ELSE {column} END",
        cases.collect::<String>()
    )
}
