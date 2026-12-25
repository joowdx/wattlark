//! 017 US3: what the owner set up and enrolled is in the new database, and what happened is not.

#[path = "f017_common/rebuild.rs"]
mod common;

use std::path::PathBuf;

use app::actions::rebuild::carried::{CARRIED, LEFT_OUT};
use app::actions::rebuild::{copy, new_file};
use app::actions::{attendants, order_numbers};
use app::models::{AuditEntity, AuditEntry, Machine, Phone, User};
use app::services::{Secret, SecretBox};
use app::support::now_ms;
use common::tablet::f013 as f013_common;
use common::{ACCOUNT_PASSWORD, Computer, busy_shop, count, number, older_shop, run, texts};
use laravel::str::Uuid;
use serde_json::{Value, json};

/// A shop whose new file is made and not yet in use.
struct Rebuilt {
    shop: Computer,
    old: PathBuf,
    new: PathBuf,
    at: i64,
}

async fn rebuild(shop: Computer) -> laravel::Result<Rebuilt> {
    let (app, places) = (shop.app(), shop.places());
    app.freeze_time();
    let made = app.scope(async || {
        let at = now_ms();
        let folder = copy::folder(&places, "Asia/Manila", at)?;
        copy::make(&places, &folder).await?;
        let old = folder.join(copy::DATABASE);
        let owner = texts(&old, "SELECT id FROM users WHERE username = 'owner'").await;
        let new = new_file::make(&places, &folder, owner[0].parse().unwrap(), at).await?;
        Ok::<_, laravel::Error>((old, new, at))
    });
    let (old, new, at) = made.await?;
    Ok(Rebuilt { shop, old, new, at })
}

impl Rebuilt {
    /// The new file in the place of the live one.
    fn in_use(self) -> Computer {
        for left in ["wattlark.db-wal", "wattlark.db-shm"] {
            let _ = std::fs::remove_file(self.shop.data().join(left));
        }
        std::fs::rename(&self.new, self.shop.database()).unwrap();
        self.shop
    }

    /// `rows` of the data before are what `table` has now, in all of `columns`.
    async fn same(&self, table: &str, columns: &str, rows: &str) {
        let row = format!("SELECT json_array({columns}) FROM {table}");
        let before = texts(&self.old, &format!("{row} WHERE {rows} ORDER BY id")).await;
        assert!(!before.is_empty(), "{table}");
        let now = texts(&self.new, &format!("{row} ORDER BY id")).await;
        assert_eq!(now, before, "{table}");
    }
}

async fn all_that_was_set_up(shop: Computer) {
    let remembered = "UPDATE users SET remember_token = 'a-token' WHERE username = 'owner'";
    run(&shop.database(), remembered).await;
    let r = rebuild(shop).await.unwrap();

    r.same(
        "shops",
        "id, name, time_zone, gap_threshold_s, currency, created_ms",
        "1",
    )
    .await;
    r.same(
        "users",
        "id, shop_id, username, password, role, enabled, created_ms",
        "1",
    )
    .await;
    assert_eq!(
        number(&r.new, "SELECT count(remember_token) FROM users").await,
        0
    );
    r.same(
        "machines",
        "id, shop_id, name, kind, active, profile_id",
        "1",
    )
    .await;
    r.same(
        "devices",
        "id, shop_id, mac, driver, account_id, model, last_ip, enabled, created_ms",
        "1",
    )
    .await;
    let account = "id, shop_id, vendor, username, hex(password_ct), hex(password_nonce),
                   password_set_ms, status";
    r.same("vendor_accounts", account, "1").await;
    let item = "id, shop_id, name, kind, unit, low_stock, icon, colour, active, created_ms";
    r.same("catalogue_items", item, "1").await;
    r.same("payment_methods", "id, shop_id, created_ms", "1")
        .await;
    let phone = "id, shop_id, name, token_hash, enrolled_by, enrolled_ms, revoked_by, revoked_ms,
                 last_seen_ms, contact_due_ms, waiting, app_version";
    r.same("phones", phone, "1").await;
    let columns = "SELECT group_concat(name) FROM pragma_table_info('%')";
    for table in ["phone_sign_ins", "phone_sessions"] {
        let columns = texts(&r.old, &columns.replace('%', table)).await;
        r.same(table, &columns[0], "1").await;
    }

    // Only what is current: an older price or code serves an older sale.
    let version = texts(&r.old, &columns.replace('%', "payment_method_versions")).await;
    r.same(
        "payment_method_versions",
        &version[0],
        "superseded_ms IS NULL",
    )
    .await;
    let names = "SELECT name FROM payment_method_versions ORDER BY name";
    assert_eq!(texts(&r.new, names).await, ["BPI", "GCash", "Maya"]);
    let code = texts(&r.old, &columns.replace('%', "payment_codes")).await;
    r.same("payment_codes", &code[0], "1").await;
    let prices = "SELECT i.name || ' ' || price_minor FROM item_prices p
                  JOIN catalogue_items i ON i.id = p.item_id ORDER BY i.name";
    let prices = texts(&r.new, prices).await;
    assert!(prices.contains(&"Wash 6500".to_owned()), "{prices:?}");
    assert_eq!(prices.len(), 8, "{prices:?}");
}

#[tokio::test]
async fn f017_as3_2_what_was_set_up_is_the_same() {
    all_that_was_set_up(busy_shop().await).await;
}

#[tokio::test]
async fn f017_as3_2_what_was_set_up_in_the_version_before_is_the_same() {
    all_that_was_set_up(older_shop().await).await;
}

/// 011 and 004: two shops, each with a product; one sold more than it had, one was retired.
#[tokio::test]
async fn f017_as3_2_stock_goes_on_with_what_is_on_hand() {
    let r = rebuild(busy_shop().await).await.unwrap();
    let stock = "SELECT i.name || ' ' || s.type || ' ' || s.delta || ' ' || u.username || ' ' ||
                        s.ts_ms || ' ' || s.arrived_ms
                 FROM stock_entries s JOIN catalogue_items i ON i.id = s.item_id
                 JOIN users u ON u.id = s.recorded_by ORDER BY i.name";
    let opening = |item: &str| format!("{item} owner {at} {at}", at = r.at);
    let expected = [
        "Bleach opening 0",
        "Detergent sachet opening 27",
        "Softener opening 7",
        "Starch opening 4",
    ];
    assert_eq!(texts(&r.new, stock).await, expected.map(opening));
}

#[tokio::test]
async fn f017_as3_2_plugs_are_on_their_machines_from_now_on() {
    let r = rebuild(busy_shop().await).await.unwrap();
    let at = r.at;
    r.same(
        "machine_devices",
        "id, shop_id, machine_id, device_id",
        "to_ms IS NULL",
    )
    .await;
    let since = "SELECT DISTINCT from_ms || ' ' || ifnull(to_ms, 'on') FROM machine_devices";
    assert_eq!(texts(&r.new, since).await, [format!("{at} on")]);

    let shop = r.in_use();
    let app = shop.app();
    app.scope(async || {
        let dryer = Machine::query().filter(Machine::name.eq("Dryer 1"));
        let dryer = dryer.first_or_fail().await.unwrap();
        let since = AuditEntry::first_ms_of(AuditEntity::Machine, dryer.id).await;
        assert_eq!(since.unwrap(), Some(at), "a machine without a plug");
    })
    .await;
}

#[tokio::test]
async fn f017_as3_2_a_machine_keeps_a_profile_that_is_not_shipped_any_more() {
    let r = rebuild(busy_shop().await).await.unwrap();
    let profiles = "SELECT m.name || ' ' || p.key || ' ' || p.version || ' ' || p.params_sha256
                    FROM machines m JOIN appliance_profiles p ON p.id = m.profile_id
                    ORDER BY m.name";
    let now = texts(&r.new, profiles).await;
    assert_eq!(now, texts(&r.old, profiles).await);
    assert_eq!(now.len(), 4);
    assert!(now[1].starts_with("Dryer 2 old-dryer 1"), "{now:?}");
}

#[tokio::test]
async fn f017_as3_2_passwords_work_and_nothing_that_happened_is_there() {
    let r = rebuild(busy_shop().await).await.unwrap();
    for table in LEFT_OUT.iter().filter(|t| **t != "audit_log") {
        assert_eq!(count(&r.new, table).await, 0, "{table}");
    }

    let shop = r.in_use();
    shop.app().scope(can_get_in).await;
}

async fn can_get_in() {
    for name in ["owner", "ana"] {
        let user = User::query().filter(User::username.eq(name));
        let user = user.first_or_fail().await.unwrap();
        let password = common::tablet::f013::f010::PASSWORD;
        assert!(
            laravel::hash::check(password, &user.password).await,
            "{name}"
        );
    }
    let secrets = laravel::resolve::<SecretBox>().await.unwrap();
    let account = app::models::Account::query().first_or_fail().await.unwrap();
    let opened: Secret = secrets
        .open(account.id, &account.password_ct, &account.password_nonce)
        .unwrap();
    assert_eq!(opened.expose(), ACCOUNT_PASSWORD);
}

/// The check of sold against counted knows a disabled plug only by this event (004 FR-013).
#[tokio::test]
async fn f017_as3_2_since_when_a_plug_is_disabled_is_kept() {
    let kept =
        "SELECT json_array(e.id, e.device_id, e.machine_id, e.kind, e.started_ms, e.ended_ms,
                                  e.actor_user_id, m.name)
                FROM events e LEFT JOIN machines m ON m.id = e.machine_id";
    let order = "ORDER BY m.name";
    let last = "WHERE e.kind = 'device_disabled' AND e.started_ms =
                  (SELECT max(started_ms) FROM events WHERE device_id = e.device_id)";
    for shop in [busy_shop().await, older_shop().await] {
        let r = rebuild(shop).await.unwrap();
        let before = texts(&r.old, &format!("{kept} {last} {order}")).await;
        assert_eq!(before.len(), 2, "{before:?}");
        assert!(before[1].contains("Dryer 1"), "{before:?}");
        assert_eq!(texts(&r.new, &format!("{kept} {order}")).await, before);

        let r = again(r).await;
        assert_eq!(texts(&r.new, &format!("{kept} {order}")).await, before);
    }
}

/// 014: number 4 is on a bag whose sale waits for the owner.
#[tokio::test]
async fn f017_as3_2_no_two_bags_get_one_number() {
    let r = rebuild(busy_shop().await).await.unwrap();
    let may_give = "SELECT n.number FROM order_numbers n JOIN phones p ON p.id = n.phone_id
                    WHERE p.name = 'Counter phone' AND n.number < 10 ORDER BY n.number";
    let may_give = may_give.replace("n.number FROM", "CAST(n.number AS TEXT) FROM");
    // 1, 2, 3 and 6 are of orders; 4 is on the bag; the sale with 5 was refused.
    assert_eq!(texts(&r.new, &may_give).await, ["5", "7", "8", "9"]);
    let given = numbers_after(r).await;
    assert!(!given.contains(&4), "{given:?}");
}

/// The numbers that the Counter phone has once it asks.
async fn numbers_after(r: Rebuilt) -> Vec<i64> {
    let shop = r.in_use();
    let app = shop.app();
    app.scope(async || {
        let phone = Phone::query().filter(Phone::name.eq("Counter phone"));
        let phone = phone.first_or_fail().await.unwrap();
        order_numbers::give(&phone, now_ms()).await.unwrap()
    })
    .await
}

/// The numbers go round: the last one given can be a low one that an order has.
#[tokio::test]
async fn f017_as3_2_new_numbers_follow_the_last_one_given() {
    let shop = busy_shop().await;
    let last = "DROP TRIGGER order_numbers_no_update;
        UPDATE order_numbers SET given_ms = given_ms + 86400000 WHERE number = 3;
        UPDATE order_numbers SET phone_id = NULL WHERE number > 9";
    run(&shop.database(), last).await;
    let r = rebuild(shop).await.unwrap();
    let kept = "SELECT number || ' ' || ifnull(phone_id, 'nobody') FROM order_numbers
                WHERE number = 3";
    assert_eq!(texts(&r.new, kept).await, ["3 nobody"]);
    let given = numbers_after(r).await;
    assert!(!given.contains(&3), "{given:?}");
    assert_eq!(given.len(), 200);
}

/// A tablet numbers its records on, and those from before are not missing.
#[tokio::test]
async fn f017_as3_7_a_device_goes_on_after_its_last_record() {
    let last = "SELECT name || ' ' || records_before FROM phones ORDER BY name";
    let expected = ["Back tablet 0", "Counter phone 21", "Lost tablet 0"];
    for shop in [busy_shop().await, older_shop().await] {
        let r = rebuild(shop).await.unwrap();
        assert_eq!(texts(&r.new, last).await, expected);

        // Again, before the tablet sent another one.
        let r = again(r).await;
        assert_eq!(texts(&r.new, last).await, expected);
    }
}

/// All that arrived since the last rebuild was a late record from before it.
#[tokio::test]
async fn f017_as3_7_a_late_record_does_not_take_a_device_back() {
    let shop = busy_shop().await;
    let of_phone = "SELECT records_before FROM phones WHERE name = 'Counter phone'";
    let later = "UPDATE phones SET records_before = 40 WHERE name = 'Counter phone'";
    run(&shop.database(), later).await;
    let r = rebuild(shop).await.unwrap();
    assert_eq!(number(&r.new, of_phone).await, 40);
}

/// A second rebuild of what the first one made.
async fn again(r: Rebuilt) -> Rebuilt {
    let shop = r.in_use();
    std::fs::remove_dir_all(only_copy(&shop)).unwrap();
    rebuild(shop).await.unwrap()
}

/// The keys tell which records the tablet need not send again, however long ago they arrived.
#[tokio::test]
async fn f017_as3_3_the_keys_of_the_records_from_before_are_kept() {
    let r = rebuild(busy_shop().await).await.unwrap();
    let arrived = "SELECT phone_id || ' ' || record_key FROM phone_records ORDER BY 1";
    let arrived = texts(&r.old, arrived).await;
    assert!(!arrived.is_empty());
    let kept = "SELECT phone_id || ' ' || record_key FROM earlier_records ORDER BY 1";
    assert_eq!(texts(&r.new, kept).await, arrived);
    assert_eq!(texts(&again(r).await.new, kept).await, arrived);
}

#[tokio::test]
async fn f017_as3_3_when_a_user_was_disabled_is_kept() {
    let shop = busy_shop().await;
    let app = shop.app();
    let ana = app.scope(async || {
        let user = |name: &'static str| User::query().filter(User::username.eq(name));
        let ana = user("ana").first_or_fail().await.unwrap();
        let owner = user("owner").first_or_fail().await.unwrap();
        let done = attendants::set_enabled(owner.id, &ana, false).await;
        done.unwrap();
        ana.id
    });
    let ana = ana.await;
    drop(app);
    let disabled =
        format!("SELECT ts_ms FROM audit_log WHERE entity_id = '{ana}' AND action = 'disable'");
    let disabled = number(&shop.database(), &disabled).await;

    let first = rebuild(shop).await.unwrap();
    assert_eq!(disabled_ms(&first).await, [(ana, disabled)]);
    assert_eq!(disabled_ms(&again(first).await).await, [(ana, disabled)]);
}

/// The users of whom the history says when they were disabled.
async fn disabled_ms(r: &Rebuilt) -> Vec<(Uuid, i64)> {
    let users = history(r).await.into_iter().filter(|e| e.entity == "user");
    let told = users.filter_map(|e| Some((e.id, e.data["disabled_ms"].as_i64()?)));
    told.collect()
}

fn only_copy(shop: &Computer) -> PathBuf {
    let mut folders = std::fs::read_dir(shop.data()).unwrap();
    let copy = folders.find_map(|entry| {
        let path = entry.unwrap().path();
        let name = path.file_name()?.to_str()?.to_owned();
        name.starts_with("before-rebuild-").then_some(path)
    });
    copy.unwrap()
}

/// A rule that a later version adds cannot be met by guessing.
#[tokio::test]
async fn f017_as3_2_a_new_column_that_must_be_filled_stops_it_by_name() {
    let shop = busy_shop().await;
    run(&shop.database(), "ALTER TABLE shops DROP COLUMN created_ms").await;
    let why = match rebuild(shop).await {
        Ok(_) => panic!("the rebuild went on"),
        Err(why) => why.to_string(),
    };
    assert!(why.contains("shops.created_ms"), "{why}");
}

struct Entry {
    entity: String,
    id: Uuid,
    data: Value,
}

/// The new history from its first entry on, all by the owner and at the time of the rebuild.
async fn history(r: &Rebuilt) -> Vec<Entry> {
    // Only the links tell the order of entries of one millisecond.
    let entries = "WITH RECURSIVE chain (hash, at) AS (
                       SELECT zeroblob(32), 0 UNION ALL
                       SELECT a.hash, at + 1 FROM audit_log a JOIN chain c ON a.prev_hash = c.hash)
                   SELECT json_array(entity, entity_id, json(data), action, u.username, ts_ms)
                   FROM chain JOIN audit_log a USING (hash)
                   JOIN users u ON u.id = a.actor_user_id ORDER BY at";
    let entries = texts(&r.new, entries).await;
    assert_eq!(entries.len() as i64, count(&r.new, "audit_log").await);
    let entry = |text: String| {
        let row: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(row[3], "carry_over");
        assert_eq!(row[4], "owner");
        assert_eq!(row[5], r.at);
        Entry {
            entity: row[0].as_str().unwrap().to_owned(),
            id: row[1].as_str().unwrap().parse().unwrap(),
            data: row[2].clone(),
        }
    };
    entries.into_iter().map(entry).collect()
}

async fn starts_with_the_copy(shop: Computer) {
    let r = rebuild(shop).await.unwrap();
    let history = history(&r).await;
    let last = "SELECT lower(hex(hash)) FROM audit_log a
                WHERE NOT EXISTS (SELECT 1 FROM audit_log n WHERE n.prev_hash = a.hash)";
    let last = texts(&r.old, last).await;
    let copy = r.old.parent().unwrap().file_name().unwrap();
    assert_eq!(history[0].entity, "shop");
    assert_eq!(history[1].entity, "shop");
    assert_ne!(history[2].entity, "shop");
    for of_shop in &history[..2] {
        let data = &of_shop.data;
        assert_eq!(data["copy"], copy.to_str().unwrap());
        assert_eq!(data["old_history"]["last_hash"], last[0]);
        assert_eq!(
            data["old_history"]["entries"],
            count(&r.old, "audit_log").await
        );
        for table in CARRIED.iter().map(|carried| carried.table) {
            assert_eq!(data["kept"][table], count(&r.new, table).await, "{table}");
        }
        // The stock goes on as new entries, and the old ones stay.
        for table in LEFT_OUT.iter().chain(&["stock_entries"]) {
            let made = format!("SELECT count(*) FROM sqlite_master WHERE name = '{table}'");
            let before = match number(&r.old, &made).await {
                0 => Value::Null,
                _ => json!(count(&r.old, table).await),
            };
            assert_eq!(data["left_out"][table], before, "{table}");
        }
    }
}

#[tokio::test]
async fn f017_as3_2_the_first_entry_names_the_copy_and_the_old_history() {
    starts_with_the_copy(busy_shop().await).await;
}

#[tokio::test]
async fn f017_as3_2_the_first_entry_after_the_version_before() {
    starts_with_the_copy(older_shop().await).await;
}

#[tokio::test]
async fn f017_as3_2_each_thing_carried_has_its_own_entry_and_no_secret() {
    let r = rebuild(busy_shop().await).await.unwrap();
    let history = history(&r).await;
    for (entity, table) in [
        ("shop", "shops"),
        ("user", "users"),
        ("account", "vendor_accounts"),
        ("device", "devices"),
        ("machine", "machines"),
        ("assignment", "machine_devices"),
        ("phone", "phones"),
        ("item", "catalogue_items"),
        ("stock", "stock_entries"),
    ] {
        let mut told: Vec<_> = history
            .iter()
            .filter(|e| e.entity == entity)
            .map(|e| e.id)
            .collect();
        told.sort_unstable();
        let ids = texts(&r.new, &format!("SELECT id FROM {table} ORDER BY id")).await;
        let ids: Vec<Uuid> = ids.iter().map(|id| id.parse().unwrap()).collect();
        assert_eq!(told, ids, "{entity}");
    }
    // The deleted method is there for the ids of its old sales, and nobody can choose it.
    let methods = history.iter().filter(|e| e.entity == "payment_method");
    let mut methods: Vec<_> = methods.map(|e| e.data["name"].as_str().unwrap()).collect();
    methods.sort_unstable();
    assert_eq!(methods, ["BPI", "GCash", "Maya"]);

    let of = |entity: &str, key: &str, value: Value| {
        let mut found = history
            .iter()
            .filter(|e| e.entity == entity && e.data[key] == value);
        found
            .next()
            .unwrap_or_else(|| panic!("{entity} {value}"))
            .data
            .clone()
    };
    assert_eq!(of("user", "username", "ana".into())["role"], "attendant");
    assert_eq!(of("machine", "name", "Dryer 2".into())["active"], false);
    assert_eq!(of("item", "name", "Softener".into())["active"], false);
    assert_eq!(of("item", "name", "Wash".into())["price_minor"], 6_500);
    assert_eq!(of("phone", "name", "Lost tablet".into())["revoked"], true);
    assert_eq!(
        of("phone", "name", "Counter phone".into())["revoked"],
        false
    );

    let secrets = "SELECT password FROM users UNION SELECT token_hash FROM phones
        UNION SELECT token_hash FROM phone_sessions
        UNION SELECT lower(hex(password_ct)) FROM vendor_accounts
        UNION SELECT lower(hex(password_nonce)) FROM vendor_accounts";
    let written = texts(&r.new, "SELECT lower(data) FROM audit_log")
        .await
        .concat();
    for secret in texts(&r.new, secrets).await {
        assert!(!written.contains(&secret.to_lowercase()));
    }
    for word in ["password", "token"] {
        assert!(!written.contains(word), "{word}");
    }
}
