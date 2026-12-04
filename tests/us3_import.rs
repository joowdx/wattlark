//! US3: bench records come across whole (spec 007 US3-AS1…AS5, contracts/cli.md
//! `wattlark:import`). Every case imports a copy of
//! tests/fixtures/bench.db (recorded by the old server on fake plugs; bench.key is its throwaway
//! master key) from a directory of its own, and checks the source's SHA-256 never changes.

mod f001_api_common;

#[path = "us3_import/refusals.rs"]
mod refusals;
#[path = "us3_import/support.rs"]
mod support;

use app::models::User;
use app::services::SecretBox;
use f001_api_common::*;
use laravel::testing::prelude::*;
use serde_json::json;
use support::*;

#[laravel::test(app = support::app)]
async fn f006_us3_as1_every_table_keeps_its_counts_and_checksums_and_the_report_lists_them(
    app: Application,
) {
    let b = bench(&app);
    let r = import(&app, &b).await;
    r.assert_successful();
    b.assert_untouched();

    let report = b.report();
    assert_eq!(report["result"], "ok");
    assert_eq!(report["source"], b.source_shown());
    assert_eq!(report["target"], target().await);
    let (started, finished) = (&report["started_ms"], &report["finished_ms"]);
    assert!(started.as_i64().unwrap() <= finished.as_i64().unwrap());
    let intact = json!({ "ok": true, "length": 5, "first_bad_seq": null });
    assert_eq!(report["chain_before"], intact);
    assert_eq!(report["chain_after"], intact);
    let listed: Vec<&str> = report["tables"]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(listed, TABLES);

    let source = b.open().await;
    for table in TABLES {
        let n = count_in(&source, table).await;
        let row = &report["tables"][table];
        assert_eq!(row["rows_source"], n, "{table}");
        assert_eq!(row["rows_target"], n, "{table}");
        assert_eq!(count(table).await, n, "{table}");
        assert_eq!(row["sha256_source"], row["sha256_target"], "{table}");
        assert_eq!(row["sha256_source"].as_str().unwrap().len(), 64, "{table}");
        let line = r
            .output()
            .lines()
            .find(|l| l.split_whitespace().next() == Some(table));
        assert!(
            line.is_some_and(|l| l.contains(&format!(" {n} rows"))),
            "{table}: {}",
            r.output()
        );
    }
    assert_eq!(report["tables"]["readings"]["rows_target"], 90);
    assert!(
        r.output()
            .contains("audit chain: 5 entries before, 5 after, verified")
    );
    assert!(r.output().contains(&b.report_path().display().to_string()));

    let key = std::fs::read(BENCH_KEY).unwrap();
    let report_text = std::fs::read_to_string(b.report_path()).unwrap();
    for text in [r.output(), r.error_output(), &report_text] {
        assert!(!text.contains(TAPO_PASSWORD));
        assert!(!text.contains(&hex::encode(&key)));
    }
}

#[laravel::test(app = support::app)]
async fn f006_us3_as1_the_old_sessions_stay_behind_and_are_counted(app: Application) {
    let b = bench(&app);
    import(&app, &b).await.assert_successful();
    assert_eq!(b.report()["skipped"], json!({ "sessions": 1 }));
    assert_eq!(count("sessions").await, 0);
}

/// 006 SC-002: every table has the same records with zero differing values.
#[laravel::test(app = support::app)]
async fn f006_sc002_every_value_comes_across_unchanged(app: Application) {
    let b = bench(&app);
    import(&app, &b).await.assert_successful();

    let source = b.open().await;
    let target = laravel::db::default_connection().unwrap();
    for table in TABLES {
        let columns = columns_of(&source, table).await;
        let ours: Vec<String> = columns.iter().map(|c| renamed(table, c)).collect();
        assert_eq!(
            dump(&target, table, &ours).await,
            dump(&source, table, &columns).await,
            "{table}"
        );
    }
}

#[laravel::test(app = support::app)]
async fn f006_us3_as2_the_chain_verifies_and_the_first_new_change_extends_it(app: Application) {
    let b = bench(&app);
    import(&app, &b).await.assert_successful();
    let mut t = Api::new(&app).await;
    t.owner = User::find(1).await.unwrap();

    let r = t.get("/api/audit/verify").await;
    r.assert_ok();
    assert_eq!(r.json(), json!({ "entries": 5, "ok": true }));
    let last_old = hex_of("SELECT hex(hash) FROM audit_log WHERE seq = 5").await;

    t.create_shop("Second").await;

    assert_eq!(scalar("SELECT max(seq) FROM audit_log").await, 6);
    let new = "SELECT hex(prev_hash) FROM audit_log WHERE seq = 6 AND entity = 'shop'";
    assert_eq!(hex_of(new).await, last_old);
    assert_eq!(
        t.get("/api/audit/verify").await.json(),
        json!({ "entries": 6, "ok": true })
    );
    b.assert_untouched();
}

#[laravel::test(app = support::app)]
async fn f006_us3_as3_the_sealed_password_opens_and_the_plug_records(app: Application) {
    let b = bench(&app);
    import(&app, &b).await.assert_successful();
    let key: [u8; 32] = std::fs::read(BENCH_KEY).unwrap().try_into().unwrap();
    let t = Api::with_secrets(&app, SecretBox::from_bytes(key)).await;

    let old_heartbeat = scalar("SELECT heartbeat_ms FROM server_runs WHERE id = 1").await;
    let old_readings = count("readings").await;
    t.lan.add(
        PLUG_IP,
        app::support::fake::PlugState::new(PLUG_MAC, TAPO_USERNAME, TAPO_PASSWORD),
    );
    t.recorder.start().await.unwrap();
    t.run_secs(5).await;

    assert!(count("readings").await > old_readings);
    let after =
        format!("SELECT count(*) FROM readings WHERE device_id = 1 AND ts_ms > {old_heartbeat}");
    assert!(scalar(&after).await > 0);
    let open_gaps =
        "SELECT count(*) FROM events WHERE device_id = 1 AND kind = 'gap' AND ended_ms IS NULL";
    assert_eq!(scalar(open_gaps).await, 0);
    assert_eq!(
        scalar("SELECT count(*) FROM vendor_accounts WHERE status = 'ok'").await,
        1
    );
    t.recorder.stop_all().await;
    b.assert_untouched();
}

#[laravel::test(app = support::app)]
async fn f006_us3_as4_the_old_owner_password_signs_in(app: Application) {
    let b = bench(&app);
    import(&app, &b).await.assert_successful();
    assert!(
        text_of("SELECT password FROM users WHERE id = 1")
            .await
            .starts_with("$argon2id$")
    );
    let t = Api::new(&app).await;

    t.login(OWNER_USERNAME, &format!("{OWNER_PASSWORD}x"))
        .await
        .assert_status(401);
    let r = t.login(OWNER_USERNAME, OWNER_PASSWORD).await;
    r.assert_ok();
    app.get("/api/me").with_cookies_from(&r).await.assert_ok();

    // Verified once, then stored as the framework's hash; the next sign-in uses that.
    assert!(
        text_of("SELECT password FROM users WHERE id = 1")
            .await
            .starts_with("$2y$")
    );
    t.login(OWNER_USERNAME, OWNER_PASSWORD).await.assert_ok();
    t.login(OWNER_USERNAME, "wrong-password-99")
        .await
        .assert_status(401);
    b.assert_untouched();
}

#[laravel::test(app = support::app)]
async fn f006_us3_as5_a_tampered_change_history_exits_3_and_writes_nothing(app: Application) {
    let mut b = bench(&app);
    b.write(&[
        "DROP TRIGGER audit_log_no_update",
        r#"UPDATE audit_log SET data = '{"name":"Elsewhere","time_zone":"Asia/Manila"}' WHERE seq = 2"#,
    ])
    .await;

    let report = refused(
        &app,
        &b,
        3,
        "audit chain breaks at seq 2",
        "refused:chain_broken",
    )
    .await;
    let broken = json!({ "ok": false, "length": 5, "first_bad_seq": 2 });
    assert_eq!(report["chain_before"], broken);
    assert_eq!(report["chain_after"], serde_json::Value::Null);
    assert_eq!(report["tables"], json!({}));
}

/// The old server's owner hashes verify with the right password only.
#[test]
fn argon2id_vectors_verify_with_the_right_password_only() {
    use app::actions::import::owner_passwords::verifies;
    let file = std::fs::read_to_string("tests/fixtures/crypto_vectors.json").unwrap();
    let vectors: serde_json::Value = serde_json::from_str(&file).unwrap();
    let all = vectors["argon2id"].as_array().unwrap();
    assert!(!all.is_empty());
    for v in all {
        let (phc, password) = (v["phc"].as_str().unwrap(), v["password"].as_str().unwrap());
        assert!(verifies(phc, password), "{phc}");
        assert!(!verifies(phc, &format!("{password}x")), "{phc}");
    }
    assert!(!verifies("not a phc string", "x"));
}

/// The migrations build the old server's schema, but for the framework's own `sessions`, the
/// owner's `password` column (research.md R6) and `login` renamed `username`.
#[laravel::test(app = support::app)]
async fn the_migrations_build_the_old_servers_schema_but_for_users_accounts_and_sessions(
    app: Application,
) {
    let b = bench(&app);
    let source = b.open().await;
    let target = laravel::db::default_connection().unwrap();
    let theirs = schema(&source).await;
    let ours = schema(&target).await;
    assert!(theirs.len() > 20, "{theirs:?}");
    for (name, sql) in &theirs {
        let changed =
            ["users", "vendor_accounts", "sessions", "_sqlx_migrations"].contains(&name.as_str());
        if !changed {
            assert_eq!(ours.get(name), Some(sql), "{name}");
        }
    }
    let users = columns_of(&target, "users").await;
    assert_eq!(
        users,
        [
            "id",
            "username",
            "password",
            "remember_token",
            "role",
            "created_ms"
        ]
    );
    let accounts = columns_of(&target, "vendor_accounts").await;
    assert!(accounts.contains(&"username".to_owned()), "{accounts:?}");
    assert!(!accounts.contains(&"login".to_owned()), "{accounts:?}");
}
