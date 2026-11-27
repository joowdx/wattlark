//! US1-AS5 and SC-005 (T028): the vendor password never appears in API responses, logs or the
//! database in readable form.

mod common;

use std::io::Write;
use std::sync::{Arc, Mutex};

use axum::http::StatusCode;
use common::*;
use serde_json::json;
use sqlx::Row;

#[derive(Clone, Default)]
struct Capture(Arc<Mutex<Vec<u8>>>);

impl Write for Capture {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[tokio::test]
async fn us1_as5_accounts_never_show_password() {
    let logs = Capture::default();
    let writer = logs.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::TRACE)
        .with_ansi(false)
        .with_writer(move || writer.clone())
        .finish();
    let _guard = tracing::subscriber::set_default(subscriber);

    let t = TestApp::with_owner().await;
    let mut responses = Vec::new();
    let f = t.register_plug().await;
    t.settle().await;
    t.run_secs(3).await;

    let r = t.get(&format!("/api/shops/{}/accounts", f.shop)).await;
    assert_eq!(r.status, StatusCode::OK);
    let a = &r.body[0];
    let mut keys: Vec<_> = a.as_object().unwrap().keys().cloned().collect();
    keys.sort();
    assert_eq!(
        keys,
        [
            "id",
            "login",
            "password_set_ms",
            "shop_id",
            "status",
            "vendor"
        ]
    );
    assert_eq!(a["login"], TAPO_LOGIN);
    assert!(a["password_set_ms"].as_i64().is_some());
    responses.push(r.text);

    // A wrong password makes the plug reject the login: errors get logged.
    let wrong = "wrong-Secret-11c0de";
    let r = t
        .put(
            &format!("/api/accounts/{}/password", f.account),
            json!({ "password": wrong }),
        )
        .await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.text);
    responses.push(r.text);
    t.run_secs(15).await;
    let r = t
        .put(
            &format!("/api/accounts/{}/password", f.account),
            json!({ "password": TAPO_PASSWORD }),
        )
        .await;
    responses.push(r.text);
    t.run_secs(2).await;
    for path in [
        format!("/api/shops/{}/accounts", f.shop),
        format!("/api/shops/{}/devices", f.shop),
        format!("/api/shops/{}/machines", f.shop),
        "/api/shops".to_string(),
    ] {
        responses.push(t.get(&path).await.text);
    }
    responses.push(t.scan(f.shop, f.account).await.text);
    // A duplicate account is rejected without echoing the body.
    responses.push(
        t.post(
            &format!("/api/shops/{}/accounts", f.shop),
            json!({ "vendor": "tplink", "login": TAPO_LOGIN, "password": TAPO_PASSWORD }),
        )
        .await
        .text,
    );

    let dump = sql_dump(&t).await;
    let logs = String::from_utf8(logs.0.lock().unwrap().clone()).unwrap();
    assert!(!logs.is_empty(), "tracing captured nothing");
    for secret in [TAPO_PASSWORD, wrong] {
        for r in &responses {
            assert!(!r.contains(secret), "password in a response: {r}");
        }
        assert!(!logs.contains(secret), "password in the logs");
        assert!(!dump.contains(secret), "password in the database");
    }
}

/// Every column of every table, as text (blobs as text too, so stray plaintext shows up).
async fn sql_dump(t: &TestApp) -> String {
    let pool = t.store().reader();
    let tables: Vec<String> = sqlx::query_scalar(
        "SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'",
    )
    .fetch_all(pool)
    .await
    .unwrap();
    let mut out = String::new();
    for table in tables {
        let cols: Vec<String> =
            sqlx::query(&format!("SELECT name FROM pragma_table_info('{table}')"))
                .fetch_all(pool)
                .await
                .unwrap()
                .iter()
                .map(|r| r.get::<String, _>("name"))
                .collect();
        for col in cols {
            let vals: Vec<Option<Vec<u8>>> =
                sqlx::query_scalar(&format!("SELECT CAST(\"{col}\" AS BLOB) FROM \"{table}\""))
                    .fetch_all(pool)
                    .await
                    .unwrap();
            for v in vals.into_iter().flatten() {
                out.push_str(&String::from_utf8_lossy(&v));
                out.push('\n');
            }
        }
    }
    assert!(out.contains(TAPO_LOGIN), "dump looks empty");
    out
}
