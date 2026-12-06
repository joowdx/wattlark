//! The secret scan shared by 001 SC-005 and 003 SC-007: what responses, the session, the logs and
//! the database show, checked for typed passwords.
#![allow(dead_code)]

use std::io::Write;
use std::sync::{Arc, Mutex};

use laravel::db;
use laravel::testing::TestResponse;

/// Every tracing line on this thread at TRACE. The test runtime has one thread, so the pollers'
/// lines land here too.
#[derive(Clone, Default)]
pub struct Logs(Arc<Mutex<Vec<u8>>>);

impl Write for Logs {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl Logs {
    pub fn capture(&self) -> tracing::subscriber::DefaultGuard {
        let writer = self.clone();
        let subscriber = tracing_subscriber::fmt()
            .with_max_level(tracing::Level::TRACE)
            .with_ansi(false)
            .with_writer(move || writer.clone())
            .finish();
        tracing::subscriber::set_default(subscriber)
    }

    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.0.lock().unwrap()).into_owned()
    }
}

async fn text(sql: String) -> String {
    db::default_connection()
        .unwrap()
        .query(db::sqlx::AssertSqlSafe(format!(
            "SELECT coalesce(({sql}), '')"
        )))
        .scalar::<String>()
        .await
        .unwrap()
        .unwrap_or_default()
}

/// Every column of every table, each value hex-encoded (sealed passwords are not UTF-8).
pub async fn sql_dump_hex() -> String {
    let tables = "SELECT group_concat(name) FROM sqlite_master
                  WHERE type = 'table' AND name NOT LIKE 'sqlite_%'";
    let mut out = String::new();
    for table in text(tables.into()).await.split(',') {
        let columns = format!("SELECT group_concat(name) FROM pragma_table_info('{table}')");
        for column in text(columns).await.split(',') {
            let values = format!("SELECT group_concat(hex(\"{column}\"), ',') FROM \"{table}\"");
            out += &text(values).await;
            out.push('\n');
        }
    }
    out
}

pub fn assert_nowhere(secrets: &[&str], seen: &str, dump: &str) {
    for secret in secrets {
        assert!(!seen.contains(secret), "{secret} was shown");
        assert!(
            !dump.contains(&hex::encode_upper(secret)),
            "{secret} is stored"
        );
    }
}

pub fn shown(r: &TestResponse) -> String {
    format!("{:?}\n{}\n", r.headers(), r.text())
}

/// The response as the browser and the next request would see it: headers, body and what the
/// request left in the session for later.
pub fn kept(r: &TestResponse) -> String {
    let session = ["_old_input", "_flash", "errors", "inertia"].map(|k| r.session(k));
    format!("{}{session:?}\n", shown(r))
}
