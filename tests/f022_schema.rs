//! f022 T009: the database itself refuses what the data model refuses (constitution II).

use laravel::db;
use laravel::testing::prelude::*;

const T: i64 = 1_800_000_000_000;

/// A fixed id that says what it is of.
fn id(n: u32) -> String {
    format!("0190a1b2-0000-7000-8000-{n:012}")
}

fn shop() -> String {
    id(1)
}
fn other_shop() -> String {
    id(2)
}
fn account() -> String {
    id(3)
}
fn meter() -> String {
    id(4)
}
fn channel() -> String {
    id(5)
}
fn second() -> String {
    id(6)
}
fn machine() -> String {
    id(7)
}

async fn exec(sql: &str) -> Result<u64, String> {
    db::default_connection()
        .map_err(|e| e.to_string())?
        .query(db::sqlx::AssertSqlSafe(sql.to_owned()))
        .update()
        .await
        .map_err(|e| e.to_string())
}

async fn ok(sql: &str) {
    exec(sql).await.unwrap_or_else(|e| panic!("{sql}: {e}"));
}

async fn refused(sql: &str) {
    assert!(exec(sql).await.is_err(), "accepted: {sql}");
}

/// One meter row; `columns` and `values` add to the required ones.
fn meter_row(n: u32, columns: &str, values: &str) -> String {
    format!(
        "INSERT INTO meters (id, shop_id, mac, driver, model, created_ms{columns}) \
         VALUES ('{}', '{}', 'AA:BB:CC:00:00:{n:02}', 'tapo', 'P110M', {T}{values})",
        id(n),
        shop()
    )
}

fn channel_row(n: u32, shop: &str, meter: &str, number: i64) -> String {
    format!(
        "INSERT INTO meter_channels (id, shop_id, meter_id, number) \
         VALUES ('{}', '{shop}', '{meter}', {number})",
        id(n)
    )
}

fn fitting_row(n: u32, shop: &str, machine: &str, channel: &str) -> String {
    format!(
        "INSERT INTO machine_channels (id, shop_id, machine_id, channel_id, from_ms) \
         VALUES ('{}', '{shop}', '{machine}', '{channel}', {T})",
        id(n)
    )
}

/// An open event of the meter; `channel` is SQL: an id in quotes or NULL.
fn event_row(n: u32, meter: &str, channel: &str, kind: &str, cause: &str) -> String {
    format!(
        "INSERT INTO events (id, shop_id, meter_id, channel_id, kind, cause, started_ms) \
         VALUES ('{}', '{}', {meter}, {channel}, '{kind}', {cause}, {T})",
        id(n),
        shop()
    )
}

/// Two shops; in the first an account, a meter with two channels and a machine.
async fn fixture() {
    for (shop, name) in [(shop(), "A"), (other_shop(), "B")] {
        ok(&format!("INSERT INTO shops (id, name, time_zone, created_ms) VALUES ('{shop}', '{name}', 'Asia/Manila', {T})")).await;
    }
    ok(&format!("INSERT INTO vendor_accounts (id, shop_id, vendor, username, password_ct, password_nonce, password_set_ms) VALUES ('{}', '{}', 'any maker', 'x@y', x'00', zeroblob(24), {T})", account(), shop())).await;
    ok(&meter_row(4, "", "")).await;
    ok(&channel_row(5, &shop(), &meter(), 1)).await;
    ok(&channel_row(6, &shop(), &meter(), 2)).await;
    let profile = app::models::ApplianceProfile::shipped_id("general-washer", 1);
    ok(&format!("INSERT INTO machines (id, shop_id, name, kind, profile_id) VALUES ('{}', '{}', 'Washer 1', 'washer', '{profile}')", machine(), shop())).await;
}

#[laravel::test]
async fn f022_a_meter_needs_a_driver_and_a_model(_app: Application) {
    fixture().await;
    let row = |columns: &str, values: &str| {
        format!(
            "INSERT INTO meters (id, shop_id, mac, created_ms{columns}) \
             VALUES ('{}', '{}', 'AA:BB:CC:00:00:20', {T}{values})",
            id(20),
            shop()
        )
    };
    refused(&row(", driver", ", 'tapo'")).await;
    refused(&row(", model", ", 'P110M'")).await;
    refused(&row(", driver, model", ", '', 'P110M'")).await;
    refused(&row(", driver, model", ", 'tapo', ''")).await;
    ok(&row(", driver, model", ", 'tapo', 'P110M'")).await;
}

#[laravel::test]
async fn f022_a_mac_is_of_one_meter_in_capitals(_app: Application) {
    fixture().await;
    let row = |mac: &str| {
        format!(
            "INSERT INTO meters (id, shop_id, mac, driver, model, created_ms) \
             VALUES ('{}', '{}', '{mac}', 'tapo', 'P110M', {T})",
            id(20),
            other_shop()
        )
    };
    refused(&row("AA:BB:CC:00:00:04")).await;
    refused(&row("aa:bb:cc:00:00:20")).await;
    refused(&row("AABBCC000020")).await;
    ok(&row("AA:BB:CC:00:00:20")).await;
}

#[laravel::test]
async fn f022_a_meter_name_has_1_to_64_characters_or_is_empty(_app: Application) {
    fixture().await;
    refused(&meter_row(20, ", name", ", ''")).await;
    let long = "é".repeat(65);
    refused(&meter_row(20, ", name", &format!(", '{long}'"))).await;
    let longest = "é".repeat(64);
    ok(&meter_row(20, ", name", &format!(", '{longest}'"))).await;
}

#[laravel::test]
async fn f022_a_meter_has_an_account_or_a_password_or_neither(_app: Application) {
    fixture().await;
    let account = account();
    let password = ", password_ct, password_nonce, password_set_ms";
    ok(&meter_row(20, ", account_id", &format!(", '{account}'"))).await;
    ok(&meter_row(21, password, ", x'00', zeroblob(24), 1")).await;
    refused(&meter_row(
        22,
        &format!(", account_id{password}"),
        &format!(", '{account}', x'00', zeroblob(24), 1"),
    ))
    .await;
}

#[laravel::test]
async fn f022_the_account_of_a_meter_is_of_its_own_shop(_app: Application) {
    fixture().await;
    refused(&format!(
        "INSERT INTO meters (id, shop_id, mac, driver, model, account_id, created_ms) \
         VALUES ('{}', '{}', 'AA:BB:CC:00:00:20', 'tapo', 'P110M', '{}', {T})",
        id(20),
        other_shop(),
        account()
    ))
    .await;
}

#[laravel::test]
async fn f022_a_password_of_a_meter_is_whole_or_not_there(_app: Application) {
    fixture().await;
    refused(&meter_row(20, ", password_ct", ", x'00'")).await;
    refused(&meter_row(20, ", password_nonce", ", zeroblob(24)")).await;
    refused(&meter_row(20, ", password_set_ms", ", 1")).await;
    refused(&meter_row(
        20,
        ", password_ct, password_nonce",
        ", x'00', zeroblob(24)",
    ))
    .await;
    refused(&meter_row(
        20,
        ", password_ct, password_nonce, password_set_ms",
        ", x'00', zeroblob(12), 1",
    ))
    .await;
}

#[laravel::test]
async fn f022_a_password_status_and_open_have_two_values(_app: Application) {
    fixture().await;
    refused(&meter_row(20, ", password_status", ", 'refused'")).await;
    refused(&meter_row(20, ", password_status", ", NULL")).await;
    refused(&meter_row(20, ", open", ", 2")).await;
    refused(&meter_row(20, ", open", ", NULL")).await;
    // A meter that was open and got a password since has none here yet.
    ok(&meter_row(
        20,
        ", password_status, open",
        ", 'needs_password', 1",
    ))
    .await;
    let defaults = format!(
        "UPDATE meters SET last_ip = '10.0.0.1' \
         WHERE id = '{}' AND password_status = 'ok' AND open = 0",
        meter()
    );
    assert_eq!(exec(&defaults).await.unwrap(), 1);
}

#[laravel::test]
async fn f022_a_channel_has_one_number_in_a_meter_of_its_shop(_app: Application) {
    fixture().await;
    refused(&channel_row(20, &shop(), &meter(), 1)).await;
    refused(&channel_row(20, &shop(), &meter(), 0)).await;
    refused(&channel_row(20, &other_shop(), &meter(), 3)).await;
    refused(&channel_row(20, &shop(), &id(99), 1)).await;
    ok(&channel_row(20, &shop(), &meter(), 3)).await;
}

#[laravel::test]
async fn f022_only_the_direction_of_a_channel_changes(_app: Application) {
    fixture().await;
    let set = |what: &str| {
        format!(
            "UPDATE meter_channels SET {what} WHERE id = '{}'",
            channel()
        )
    };
    refused("DELETE FROM meter_channels").await;
    refused(&set("number = 9")).await;
    refused(&set(&format!("id = '{}'", id(99)))).await;
    refused(&set("reversed = 2")).await;
    ok(&set("reversed = 1")).await;
    ok(&set("reversed = 0")).await;
}

#[laravel::test]
async fn f022_a_machine_and_a_channel_are_together_once(_app: Application) {
    fixture().await;
    let profile = app::models::ApplianceProfile::shipped_id("general-washer", 1);
    let washer_2 = id(8);
    ok(&format!("INSERT INTO machines (id, shop_id, name, kind, profile_id) VALUES ('{washer_2}', '{}', 'Washer 2', 'washer', '{profile}')", shop())).await;
    refused(&fitting_row(20, &other_shop(), &machine(), &channel())).await;
    // A meter is not a channel.
    refused(&fitting_row(20, &shop(), &machine(), &meter())).await;
    ok(&fitting_row(20, &shop(), &machine(), &channel())).await;
    refused(&fitting_row(21, &shop(), &machine(), &second())).await;
    refused(&fitting_row(21, &shop(), &washer_2, &channel())).await;
    // Two channels of one meter measure two machines.
    ok(&fitting_row(21, &shop(), &washer_2, &second())).await;

    refused("DELETE FROM machine_channels").await;
    refused(&format!(
        "UPDATE machine_channels SET channel_id = '{}' WHERE id = '{}'",
        second(),
        id(20)
    ))
    .await;
    let close = format!(
        "UPDATE machine_channels SET to_ms = {T} WHERE id = '{}'",
        id(20)
    );
    ok(&close).await;
    refused(&close).await;
    ok(&fitting_row(22, &shop(), &machine(), &channel())).await;
}

#[laravel::test]
async fn f022_readings_are_of_a_channel_and_may_not_know_the_switch(_app: Application) {
    fixture().await;
    let reading = |channel: &str, shop: &str, power: &str, relay: &str| {
        format!(
            "INSERT INTO readings (channel_id, ts_ms, shop_id, power_w, relay_on) \
             VALUES ('{channel}', {T}, '{shop}', {power}, {relay})"
        )
    };
    refused(&reading(&meter(), &shop(), "1", "1")).await;
    refused(&reading(&channel(), &other_shop(), "1", "1")).await;
    refused(&reading(&channel(), &shop(), "-1", "1")).await;
    refused(&reading(&channel(), &shop(), "1", "2")).await;
    ok(&reading(&channel(), &shop(), "1", "NULL")).await;
    refused(&reading(&channel(), &shop(), "2", "1")).await;
    // The other channel at the same moment is another reading.
    ok(&reading(&second(), &shop(), "2", "1")).await;

    let minute = |channel: &str, off: &str| {
        format!(
            "INSERT INTO readings_minute (channel_id, minute_ms, shop_id, samples, power_avg_w, \
             power_min_w, power_max_w, energy_wh, relay_off_any) \
             VALUES ('{channel}', {}, '{}', 1, 1, 1, 1, 0, {off})",
            T - T % 60_000,
            shop()
        )
    };
    refused(&minute(&channel(), "2")).await;
    ok(&minute(&channel(), "NULL")).await;
    refused(&minute(&channel(), "0")).await;
    ok(&minute(&second(), "0")).await;
}

#[laravel::test]
async fn f022_an_old_reading_goes_only_with_the_summary_of_its_own_channel(_app: Application) {
    fixture().await;
    let old = 1_500_000_000_000_i64;
    let summary = |channel: &str| {
        format!(
            "INSERT INTO readings_minute (channel_id, minute_ms, shop_id, samples, power_avg_w, \
             power_min_w, power_max_w, energy_wh) VALUES ('{channel}', {old}, '{}', 1, 1, 1, 1, 0)",
            shop()
        )
    };
    ok(&format!(
        "INSERT INTO readings (channel_id, ts_ms, shop_id, power_w) VALUES ('{}', {old}, '{}', 1)",
        channel(),
        shop()
    ))
    .await;
    ok(&summary(&second())).await;
    refused("DELETE FROM readings").await;
    ok(&summary(&channel())).await;
    ok("DELETE FROM readings").await;
}

#[laravel::test]
async fn f022_an_event_is_of_a_meter_or_of_one_of_its_channels(_app: Application) {
    fixture().await;
    ok(&meter_row(20, "", "")).await;
    let (meter, channel) = (format!("'{}'", meter()), format!("'{}'", channel()));
    let (other, silent) = (format!("'{}'", id(20)), "'meter_error'");
    refused(&event_row(30, &other, &channel, "gap", silent)).await;
    refused(&event_row(30, "NULL", &channel, "gap", silent)).await;
    refused(&event_row(30, "NULL", "NULL", "gap", silent)).await;
    refused(&event_row(30, &meter, "NULL", "clock_adjusted", "NULL")).await;
    refused(&event_row(30, &meter, &channel, "meter_disabled", "NULL")).await;
    ok(&event_row(30, &meter, "NULL", "gap", silent)).await;
    ok(&event_row(31, &meter, &channel, "gap", silent)).await;
    ok(&event_row(32, &meter, &channel, "relay_off", "NULL")).await;
    ok(&event_row(33, "NULL", "NULL", "storage_low", "NULL")).await;

    let moved = format!("UPDATE events SET channel_id = '{}'", second());
    refused(&format!("{moved} WHERE id = '{}'", id(31))).await;
    ok(&format!(
        "UPDATE events SET ended_ms = {T} WHERE id = '{}'",
        id(31)
    ))
    .await;
    refused("DELETE FROM events").await;
}

#[laravel::test]
async fn f022_cycles_and_activity_are_of_a_channel(_app: Application) {
    fixture().await;
    let profile = app::models::ApplianceProfile::shipped_id("general-washer", 1);
    let cycle = |channel: &str| {
        format!(
            "INSERT INTO cycles (id, shop_id, machine_id, channel_id, profile_id, started_ms, \
             status, profile_not_validated, created_ms) \
             VALUES ('{}', '{}', '{}', '{channel}', '{profile}', {T}, 'in_progress', 0, {T})",
            id(40),
            shop(),
            machine()
        )
    };
    refused(&cycle(&meter())).await;
    ok(&cycle(&channel())).await;
    refused(&format!("UPDATE cycles SET channel_id = '{}'", second())).await;
    let activity = |channel: &str| {
        format!(
            "INSERT INTO unrecognised_activity (id, shop_id, machine_id, channel_id, profile_id, \
             started_ms, ended_ms, energy_wh, peak_w, created_ms) \
             VALUES ('{}', '{}', '{}', '{channel}', '{profile}', {T}, {T}, 1, 1, {T})",
            id(41),
            shop(),
            machine()
        )
    };
    refused(&activity(&meter())).await;
    ok(&activity(&channel())).await;
}
