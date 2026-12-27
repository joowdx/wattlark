//! What a rebuild does with each table (017 data-model.md). A table added later goes in one of the
//! two lists; until then the command stops at it, and so does a test.

/// Rows of the data before (`old`) that go on, under the same ids.
pub struct Carried {
    pub table: &'static str,
    /// Which rows: a condition on `o`, a row of the table in the data before.
    pub rows: &'static str,
    /// Columns that do not keep their value, each with what it gets.
    pub set: &'static [(&'static str, &'static str)],
    /// Columns that older data does not have, each with what it gets instead of its default.
    pub missing: &'static [(&'static str, &'static str)],
    /// Whether the database makes rows of its own with each shop, which those of the data before
    /// take the place of (028).
    pub made: bool,
}

/// Stands for the time of the rebuild in [`Carried::set`].
pub const NOW: &str = "{now}";

const fn all(table: &'static str) -> Carried {
    some(table, "1")
}

const fn some(table: &'static str, rows: &'static str) -> Carried {
    Carried {
        table,
        rows,
        set: &[],
        missing: &[],
        made: false,
    }
}

/// Numbers that a tablet may still give: without an order, and not on a sale that waits for the
/// owner (`order_numbers::give`).
macro_rules! may_be_given {
    () => {
        "(o.phone_id IS NOT NULL
          AND NOT EXISTS (SELECT 1 FROM old.orders r WHERE r.number_id = o.id)
          AND NOT EXISTS (
              SELECT 1 FROM old.phone_records r
              WHERE r.phone_id = o.phone_id AND r.kind = 'sale' AND r.outcome = 'held'
                AND json_extract(r.payload, '$.data.order_number') = o.number
                AND NOT EXISTS (SELECT 1 FROM old.held_decisions d WHERE d.record_id = r.id)))"
    };
}

/// In an order that has each row after those it names.
pub const CARRIED: &[Carried] = &[
    all("shops"),
    all("shop_icons"),
    Carried {
        made: true,
        ..all("queues")
    },
    Carried {
        made: true,
        ..all("queue_steps")
    },
    Carried {
        // Signing in on the web again is left to each person, as `sessions` are left out.
        set: &[("remember_token", "NULL")],
        ..all("users")
    },
    // Those the program ships are there already.
    some(
        "appliance_profiles",
        "o.id NOT IN (SELECT id FROM main.appliance_profiles)",
    ),
    all("machines"),
    all("vendor_accounts"),
    all("meters"),
    all("meter_channels"),
    Carried {
        set: &[("from_ms", NOW)],
        ..some("machine_channels", "o.to_ms IS NULL")
    },
    // Before the items, as each variant names the item it is of (025).
    all("item_families"),
    Carried {
        // As a new item starts (021 FR-002).
        missing: &[(
            "asks_name",
            "CASE WHEN o.kind IN ('washer', 'dryer') THEN 'optional' ELSE 'no' END",
        )],
        ..all("catalogue_items")
    },
    all("item_options"),
    all("item_option_values"),
    // Not those from before the variants of an item were turned off.
    some(
        "variant_values",
        "EXISTS (SELECT 1 FROM old.catalogue_items i JOIN old.item_options p
                     ON p.family_id = i.family_id
                 WHERE i.id = o.item_id AND p.id = o.option_id)",
    ),
    some(
        "item_prices",
        "o.id = (SELECT p.id FROM old.item_prices p WHERE p.item_id = o.item_id
                 ORDER BY p.from_ms DESC, p.id DESC LIMIT 1)",
    ),
    // How each item is sold now, and which add-ons it offers, from when that was (024).
    some(
        "item_ways",
        "o.id = (SELECT w.id FROM old.item_ways w WHERE w.item_id = o.item_id
                 ORDER BY w.from_ms DESC, w.id DESC LIMIT 1)",
    ),
    some(
        "add_on_sets",
        "o.id = (SELECT s.id FROM old.add_on_sets s WHERE s.item_id = o.item_id
                 ORDER BY s.from_ms DESC, s.id DESC LIMIT 1)",
    ),
    some(
        "add_on_set_items",
        "o.set_id IN (SELECT id FROM main.add_on_sets)",
    ),
    some(
        "add_on_set_not_for",
        "EXISTS (SELECT 1 FROM main.add_on_sets s
                     JOIN main.catalogue_items i ON i.id = s.item_id
                     JOIN main.item_options p ON p.family_id = i.family_id
                     JOIN main.item_option_values v ON v.option_id = p.id
                 WHERE s.id = o.set_id AND v.id = o.value_id)",
    ),
    // The present set of each package, from when it was: a sale made before may still arrive.
    some(
        "package_parts",
        "o.from_ms = (SELECT MAX(p.from_ms) FROM old.package_parts p
                      WHERE p.package_id = o.package_id)",
    ),
    some(
        "package_part_items",
        "o.part_id IN (SELECT id FROM main.package_parts)",
    ),
    // What each item uses now, and what each package leaves out of it, from when that was (027).
    some(
        "use_sets",
        "o.id = (SELECT s.id FROM old.use_sets s WHERE s.item_id = o.item_id
                 ORDER BY s.from_ms DESC, s.id DESC LIMIT 1)",
    ),
    some(
        "use_set_items",
        "o.set_id IN (SELECT id FROM main.use_sets)",
    ),
    some(
        "left_out_sets",
        "o.id = (SELECT s.id FROM old.left_out_sets s WHERE s.package_id = o.package_id
                 ORDER BY s.from_ms DESC, s.id DESC LIMIT 1)",
    ),
    some(
        "left_out_items",
        "o.set_id IN (SELECT id FROM main.left_out_sets)",
    ),
    all("payment_methods"),
    some(
        "payment_codes",
        "o.id IN (SELECT v.code_id FROM old.payment_method_versions v
                  WHERE v.superseded_ms IS NULL)",
    ),
    some("payment_method_versions", "o.superseded_ms IS NULL"),
    all("phones"),
    // With those of the records that arrived since: `new_file::count_from_before`.
    all("earlier_records"),
    all("phone_sign_ins"),
    all("phone_sessions"),
    Carried {
        // The last one given is always there, so that the next new number follows it.
        rows: concat!(
            may_be_given!(),
            " OR o.id = (SELECT n.id FROM old.order_numbers n WHERE n.shop_id = o.shop_id
                         ORDER BY n.given_ms DESC, n.number DESC LIMIT 1)"
        ),
        set: &[(
            "phone_id",
            concat!("CASE WHEN ", may_be_given!(), " THEN o.phone_id END"),
        )],
        ..all("order_numbers")
    },
    // Since when a disabled meter is: sold against counted knows it only from there (004 FR-013).
    some(
        "events",
        "o.id = (SELECT e.id FROM old.events e JOIN old.meters m ON m.id = e.meter_id
                 WHERE m.id = o.meter_id AND NOT m.enabled AND e.kind = 'meter_disabled'
                 ORDER BY e.started_ms DESC, e.id DESC LIMIT 1)",
    ),
    // Written new: the stock on hand as one opening entry for each counted product.
    some("stock_entries", "0"),
];

pub const LEFT_OUT: &[&str] = &[
    "sales",
    "sale_lines",
    "sale_line_parts",
    "sale_add_ons",
    "order_additions",
    "void_requests",
    "void_decisions",
    "later_payments",
    "payment_undo_requests",
    "payment_undo_decisions",
    "receipt_photos",
    "receipt_details",
    "received_entries",
    "service_photos",
    "service_photo_changes",
    "service_photo_files",
    "orders",
    "queue_entries",
    "entry_things",
    "sale_names",
    "held_names",
    "shifts",
    "shift_method_totals",
    "phone_records",
    "held_decisions",
    "phone_stretches",
    "readings",
    "readings_minute",
    "cycles",
    "cycle_gaps",
    "unrecognised_activity",
    "server_runs",
    "audit_log",
    "enrolment_codes",
    "sessions",
    "cache",
    "cache_locks",
];

/// Tables that only older data has, left out too.
const GONE: &[&str] = &["order_names"];

/// Tables that have another name in older data, and are carried over (`old_names`).
const RENAMED: &[&str] = &["devices", "machine_devices"];

/// The database's own.
pub const OWN: &[&str] = &["migrations", "sqlite_sequence"];

/// Those of `tables` that are in neither list.
pub fn unlisted(tables: &[String]) -> Vec<&str> {
    let listed = |table: &str| {
        CARRIED.iter().any(|c| c.table == table)
            || LEFT_OUT.contains(&table)
            || GONE.contains(&table)
            || RENAMED.contains(&table)
            || OWN.contains(&table)
    };
    let tables = tables.iter().map(String::as_str);
    tables.filter(|t| !listed(t)).collect()
}
