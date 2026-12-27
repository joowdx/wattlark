//! What 022 renamed, for data of a version before it (022 data-model.md "A shop that was filled
//! before"). Such data has `devices`.

use laravel::db;

use super::carried::{Carried, NOW};

/// Where the rows of a table are in older data, when that is not under its own name and columns.
pub struct Older {
    /// The table in older data.
    pub from: &'static str,
    /// What is copied in place of the row of `CARRIED` for the same table.
    pub carried: Carried,
}

const OLDER: &[Older] = &[
    Older {
        from: "devices",
        carried: Carried {
            table: "meters",
            rows: "1",
            set: &[
                (
                    "driver",
                    "CASE o.driver WHEN 'tapo.p110m' THEN 'tapo'
                                   WHEN 'fake.plug' THEN 'simulated' ELSE o.driver END",
                ),
                ("model", "COALESCE(NULLIF(TRIM(o.model), ''), 'P110M')"),
            ],
            missing: &[],
            made: false,
        },
    },
    Older {
        from: "devices",
        carried: Carried {
            table: "meter_channels",
            rows: "1",
            // Each of these had one load, whose readings are found by the same id.
            set: &[("meter_id", "o.id"), ("number", "1"), ("reversed", "0")],
            missing: &[],
            made: false,
        },
    },
    Older {
        from: "machine_devices",
        carried: Carried {
            table: "machine_channels",
            rows: "o.to_ms IS NULL",
            set: &[("channel_id", "o.device_id"), ("from_ms", NOW)],
            missing: &[],
            made: false,
        },
    },
    Older {
        from: "events",
        carried: Carried {
            table: "events",
            rows: "o.id = (SELECT e.id FROM old.events e JOIN old.devices d ON d.id = e.device_id
                 WHERE d.id = o.device_id AND NOT d.enabled AND e.kind = 'device_disabled'
                 ORDER BY e.started_ms DESC, e.id DESC LIMIT 1)",
            set: &[
                ("kind", "'meter_disabled'"),
                ("meter_id", "o.device_id"),
                ("channel_id", "NULL"),
            ],
            missing: &[],
            made: false,
        },
    },
];

/// How `table` is read from older data, if not as it is now.
pub fn of(table: &str) -> Option<&'static Older> {
    OLDER.iter().find(|older| older.carried.table == table)
}

/// Whether the database under the name `schema` is from before 022.
pub async fn are_in(schema: &str) -> laravel::Result<bool> {
    let columns: Vec<(String,)> =
        db::query!("SELECT name FROM pragma_table_info('devices', {schema})")
            .select_as()
            .await?;
    Ok(!columns.is_empty())
}
