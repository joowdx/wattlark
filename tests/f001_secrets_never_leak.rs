//! 001 US1-AS5 / SC-005 and 005: a vendor password, accepted or refused, never comes back in an
//! API response, a log line, a page, a redirect, the session or the database.

mod f001_api_common;

use std::io::Write;
use std::sync::{Arc, Mutex};

use f001_api_common::*;
use laravel::db;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

const WRONG: &str = "wrong-Secret-11c0de";
const ACCOUNT: [&str; 6] = [
    "id",
    "password_set_ms",
    "shop_id",
    "status",
    "username",
    "vendor",
];

/// Every tracing line on this thread at TRACE. The test runtime has one thread, so the pollers'
/// lines land here too.
#[derive(Clone, Default)]
struct Logs(Arc<Mutex<Vec<u8>>>);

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
    fn capture(&self) -> tracing::subscriber::DefaultGuard {
        let writer = self.clone();
        let subscriber = tracing_subscriber::fmt()
            .with_max_level(tracing::Level::TRACE)
            .with_ansi(false)
            .with_writer(move || writer.clone())
            .finish();
        tracing::subscriber::set_default(subscriber)
    }

    fn text(&self) -> String {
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
async fn sql_dump_hex() -> String {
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
    assert!(
        out.contains(&hex::encode_upper(TAPO_USERNAME)),
        "the dump is empty"
    );
    out
}

fn assert_nowhere(secrets: &[&str], seen: &str, dump: &str) {
    for secret in secrets {
        assert!(!seen.contains(secret), "{secret} was shown");
        assert!(
            !dump.contains(&hex::encode_upper(secret)),
            "{secret} is stored"
        );
    }
}

fn shown(r: &TestResponse) -> String {
    format!("{:?}\n{}\n", r.headers(), r.text())
}

#[laravel::test]
async fn us1_as5_accounts_never_show_password(app: Application) {
    let logs = Logs::default();
    let _capture = logs.capture();
    let t = Api::with_owner(&app).await;
    let f = t.register_plug().await;
    t.run_secs(3).await;
    let mut seen = String::new();

    let r = t.get(&format!("/api/shops/{}/accounts", f.shop)).await;
    r.assert_ok();
    assert_eq!(keys(&r.json()[0]), ACCOUNT);
    assert_eq!(r.json()[0]["username"], TAPO_USERNAME);
    assert!(r.json()[0]["password_set_ms"].is_i64());
    seen += &shown(&r);

    // The plug refuses the wrong password, and the refusals get logged.
    let password = format!("/api/accounts/{}/password", f.account);
    let r = t.put(&password, json!({ "password": WRONG })).await;
    r.assert_ok();
    seen += &shown(&r);
    t.run_secs(15).await;
    seen += &shown(&t.put(&password, json!({ "password": TAPO_PASSWORD })).await);
    t.run_secs(2).await;
    for list in ["accounts", "devices", "machines"] {
        seen += &shown(&t.get(&format!("/api/shops/{}/{list}", f.shop)).await);
    }
    seen += &shown(&t.get("/api/shops").await);
    seen += &shown(&t.scan(f.shop, f.account).await);
    // A duplicate account is refused without echoing the body.
    let again = json!({ "vendor": "tplink", "username": TAPO_USERNAME, "password": TAPO_PASSWORD });
    let accounts = format!("/api/shops/{}/accounts", f.shop);
    seen += &shown(&t.post(&accounts, again).await);

    let logs = logs.text();
    assert!(
        logs.contains("authentication failed"),
        "the pollers' lines were not captured"
    );
    seen += &logs;
    assert_nowhere(&[TAPO_PASSWORD, WRONG], &seen, &sql_dump_hex().await);
    t.recorder.stop_all().await;
}

#[laravel::test]
async fn sc005_api_responses_logs_and_database_never_show_password(app: Application) {
    let logs = Logs::default();
    let _capture = logs.capture();
    let t = Api::with_owner(&app).await;
    let f = t.register_plug().await;
    let accounts = format!("/api/shops/{}/accounts", f.shop);
    let password = format!("/api/accounts/{}/password", f.account);
    let mut seen = String::new();

    let r = t.get(&accounts).await;
    assert_eq!(keys(&r.json()[0]), ACCOUNT);
    seen += &shown(&r);
    let r = t.put(&password, json!({ "password": WRONG })).await;
    r.assert_ok();
    seen += &shown(&r);
    // The plugs refuse the wrong password: the 422 does not echo it.
    let r = t.scan(f.shop, f.account).await;
    r.assert_status(422);
    seen += &shown(&r);
    seen += &shown(&t.put(&password, json!({ "password": TAPO_PASSWORD })).await);
    for list in ["accounts", "devices", "machines"] {
        seen += &shown(&t.get(&format!("/api/shops/{}/{list}", f.shop)).await);
    }
    seen += &shown(&t.get("/api/shops").await);
    seen += &shown(&t.get("/api/audit").await);
    seen += &shown(&t.scan(f.shop, f.account).await);
    let again = json!({ "vendor": "tplink", "username": TAPO_USERNAME, "password": TAPO_PASSWORD });
    seen += &shown(&t.post(&accounts, again).await);
    let malformed = json!({ "vendor": "nope", "username": "x", "password": WRONG });
    seen += &shown(&t.post(&accounts, malformed).await);

    seen += &logs.text();
    let secrets = [TAPO_PASSWORD, WRONG, OWNER_PASSWORD];
    assert_nowhere(&secrets, &seen, &sql_dump_hex().await);
    t.recorder.stop_all().await;
}

/// The response as the browser and the next request would see it: headers, body and what the
/// request left in the session for later.
fn kept(r: &TestResponse) -> String {
    let session = ["_old_input", "_flash", "errors", "inertia"].map(|k| r.session(k));
    format!("{}{session:?}\n", shown(r))
}

#[laravel::test]
async fn sc005_ui_forms_never_show_password(app: Application) {
    let t = Api::with_owner(&app).await;
    let owner = t.owner();
    let shop = t.create_shop("Main").await;
    let typed = [
        "typed-on-a-screen-1",
        "typed-on-a-screen-2",
        "typed-on-a-screen-3",
    ];
    let list = format!("/shops/{shop}/accounts");
    let mut seen = String::new();
    let post = async |login: &str, password: &str| {
        let form = [
            ("vendor", "tplink"),
            ("username", login),
            ("password", password),
        ];
        let r = app
            .post(&list)
            .acting_as(owner)
            .from(&list)
            .form(form)
            .await;
        r.assert_redirect_to(&list);
        let next = app.get(&list).acting_as(owner).with_cookies_from(&r).await;
        kept(&r) + &kept(&next)
    };

    // Refused (no login), then accepted.
    seen += &post("", typed[0]).await;
    seen += &post(TAPO_USERNAME, typed[1]).await;
    let account = app::models::Account::query()
        .first()
        .await
        .unwrap()
        .expect("the account")
        .id;
    // Entered again, then refused (empty).
    let path = format!("/accounts/{account}/password");
    for password in [typed[2], ""] {
        let form = [("password", password)];
        let r = app.put(&path).acting_as(owner).from(&list).form(form).await;
        r.assert_redirect_to(&list);
        seen += &kept(&r);
    }

    let version = app
        .get("/system")
        .acting_as(owner)
        .await
        .assert_inertia()
        .page()
        .version
        .clone();
    let screens = "settings status events machines accounts plugs plugs/scan";
    let mut paths: Vec<String> = screens
        .split(' ')
        .map(|s| format!("/shops/{shop}/{s}"))
        .collect();
    paths.extend(["/", "/shops/new", "/system"].map(String::from));
    for path in paths {
        seen += &kept(&app.get(&path).acting_as(owner).await);
        let visit = app
            .get(&path)
            .acting_as(owner)
            .header("x-inertia", "true")
            .header("x-inertia-version", &version)
            .await;
        seen += &kept(&visit);
    }

    assert!(seen.contains(TAPO_USERNAME));
    assert_nowhere(&typed, &seen, &sql_dump_hex().await);
    t.recorder.stop_all().await;
}

#[laravel::test]
async fn f005_no_password_in_props_flash_old_input_or_url(app: Application) {
    let t = Api::with_owner(&app).await;
    let owner = t.owner();
    let shop = t.create_shop("Main").await;
    let list = format!("/shops/{shop}/accounts");
    let post = async |login: &str| {
        let form = [
            ("vendor", "tplink"),
            ("username", login),
            ("password", TAPO_PASSWORD),
        ];
        let r = app
            .post(&list)
            .acting_as(owner)
            .from(&list)
            .form(form)
            .await;
        r.assert_redirect_to(&list)
            .assert_session_missing_input("password");
        assert!(!r.header("location").unwrap().contains(TAPO_PASSWORD));
        assert!(!kept(&r).contains(TAPO_PASSWORD));
        let next = app.get(&list).acting_as(owner).with_cookies_from(&r).await;
        assert!(!next.text().contains(TAPO_PASSWORD));
        next
    };

    // A refused form keeps the login, never the password.
    post("").await.assert_inertia().has("errors.username");
    post(TAPO_USERNAME)
        .await
        .assert_inertia()
        .flash("success", format!("Account {TAPO_USERNAME} added."));
    t.recorder.stop_all().await;
}
