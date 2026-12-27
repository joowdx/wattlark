//! 022 AS2-9 and SC-008: no password that was typed for a meter or an account, taken or refused,
//! can be found again: not on a page, in an answer of the API, on the live feed, in the change
//! history, in an event, in the log or in the database file.

use crate::f001_recorder_common;
use crate::f022_common::page;
use crate::leaks;

use std::fs;

use app::http::resources::LiveEvent;
use app::models::Meter;
use app::services::LiveMsg;
use app::support::fake::{FAKE_OWN_PASSWORD, MeterState};
use f001_recorder_common::*;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use leaks::{Logs, assert_nowhere, kept, sql_dump_hex};
use page::*;
use serde_json::json;
use tempfile::TempDir;
use tokio::sync::broadcast::{Receiver, error::TryRecvError};

/// What a meter takes and refuses here, beside the first passwords of the fakes.
const RIGHT: [&str; 2] = ["right-Shared-5b1e70", "right-Own-c93d24"];
const WRONG: [&str; 2] = ["wrong-Shared-8f0a16", "wrong-Own-27be4d"];
const ADDED: [&str; 3] = [
    "added-Shared-e61c09",
    "added-Own-40d7fa",
    "added-Late-b2835c",
];
const NEVER: [&str; 2] = ["never-Shared-19ac6e", "never-Own-d5f307"];

const SCREENS: &str = "settings status events machines meters queue released unpaid counter \
    attendants devices prices payments voids held shifts items stock reconciliations";

thread_local! {
    /// Deleted when the test's thread ends.
    static DIR: TempDir = TempDir::new().unwrap();
}

/// An app on its own database file, so that the file itself can be searched. The usual test app
/// never commits.
fn on_its_own_file() -> Application {
    let file = DIR.with(|dir| dir.path().join("shop.db"));
    let url = format!("sqlite://{}?mode=rwc&journal_mode=wal", file.display());
    app::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_env("DATABASE_URL", url)
        .create()
}

/// The database and what SQLite keeps beside it, as text.
fn database_files() -> String {
    let files = DIR.with(|dir| fs::read_dir(dir.path()).unwrap());
    files
        .map(|file| fs::read(file.unwrap().path()).unwrap())
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
        .collect()
}

/// Everything there is to look at, from before the first password on.
struct Search<'a> {
    p: Page<'a>,
    logs: Logs,
    feed: Receiver<LiveMsg>,
    /// The answers to the forms, with what they left in the session.
    seen: String,
}

impl<'a> Search<'a> {
    async fn new(app: &'a Application, logs: Logs) -> Self {
        app.command("migrate --force").await.assert_successful();
        let p = Page::new(app).await;
        let feed = p.t.recorder.live().subscribe();
        Self {
            p,
            logs,
            feed,
            seen: String::new(),
        }
    }

    /// Keeps the answer, and the page after it when it leads to one.
    async fn keep(&mut self, answer: &TestResponse) {
        self.seen += &kept(answer);
        if answer.status().is_redirection() {
            self.seen += &kept(&self.p.after(answer).await);
        }
    }

    /// Saves a refused and a taken password, on the site and through the API.
    async fn new_password(&mut self, to: &str, wrong: &str, right: &str) {
        for (password, status) in [(wrong, 422), (right, 200)] {
            let form = self.p.save(to, password).await;
            self.keep(&form).await;
            let answer = self.p.api_save(to, password).await;
            answer.assert_status(status);
            self.keep(&answer).await;
        }
    }

    /// Sends Add meter for meter `n` with this sign-in, on the site and then through the API.
    async fn add(&mut self, n: u8, sign_in: &[(&str, &str)], status: u16) {
        let mut body = json!({ "mac": mac(n), "ip": ip(n), "move": false });
        for (field, value) in sign_in {
            body[*field] = json!(value);
        }
        let meters = self.p.path("meters");
        for path in [format!("/api{meters}"), meters.clone()] {
            let post = self.p.app.post(&path).acting_as(&self.p.t.owner);
            let answer = post.from(&meters).json(&body).await;
            if path != meters {
                answer.assert_status(status);
            }
            self.keep(&answer).await;
        }
    }

    /// Every page of the owner and every answer of the API, which must all be there.
    async fn look_everywhere(&mut self) {
        let shop = self.p.shop.id;
        let mut paths: Vec<String> = SCREENS
            .split_whitespace()
            .map(|screen| self.p.path(screen))
            .collect();
        for row in self.p.rows().await {
            for channel in row["channels"].as_array().unwrap() {
                let id = channel["id"].as_str().unwrap();
                let (from, to) = (self.p.t.now() - 3_600_000, self.p.t.now() + 1);
                paths.push(format!(
                    "/api/readings?channel_id={id}&from_ms={from}&to_ms={to}"
                ));
                if let Some(machine) = channel["machine_id"].as_str() {
                    paths.push(self.p.path(&format!("machines/{machine}/readings")));
                    paths.push(format!("/machines/{machine}/reconciliation"));
                }
            }
        }
        for list in ["accounts", "meters", "machines", "status"] {
            paths.push(format!("/api/shops/{shop}/{list}"));
        }
        paths.push(format!("/api/events?shop_id={shop}&limit=500"));
        let others = "/system /shops/new /api/shops /api/me /api/health /api/audit?limit=500";
        paths.extend(others.split(' ').map(String::from));
        for path in paths {
            let page = self.p.get(&path).await;
            assert!(page.status().is_success(), "{path}: {}", page.status());
            self.seen += &kept(&page);
        }
    }

    /// What the live feed sent since the start, and what it opens with now.
    fn look_at_live(&mut self) {
        let (shop, live) = (self.p.shop.id, self.p.t.recorder.live());
        let mut events = LiveEvent::opening(shop, live.snapshot());
        loop {
            match self.feed.try_recv() {
                Ok(message) => events.extend(LiveEvent::change(shop, &message)),
                Err(TryRecvError::Lagged(_)) => {}
                Err(_) => break,
            }
        }
        assert!(!events.is_empty(), "the live feed is empty");
        self.seen += &format!("{events:?}");
    }

    /// Looks everywhere and finds none of `secrets`. What must be there shows that it did look.
    async fn finds_none_of(mut self, secrets: &[&str]) {
        self.look_everywhere().await;
        self.look_at_live();
        let (log, files) = (self.logs.text(), database_files());
        for (place, text, there) in [
            ("the pages", &self.seen, TAPO_USERNAME),
            ("the events", &self.seen, "auth_failed"),
            ("the change history", &self.seen, "set_password"),
            ("the log", &log, "authentication failed"),
            ("the database", &files, TAPO_USERNAME),
        ] {
            assert!(text.contains(there), "{place} do not have {there}");
        }
        let all = [self.seen.as_str(), &log, &files].concat();
        assert_nowhere(secrets, &all, &sql_dump_hex().await);
        self.p.t.stop().await;
    }

    /// A meter on an account and one with its own password, both changed in their maker's app
    /// until the server is refused; then the new ones are typed, wrong and right.
    async fn passwords_change(&mut self) {
        let account = self.p.account(TAPO_USERNAME).await;
        let shared = self.p.with_account(&account, 1).await;
        let own = self.p.without_account(FAKE_OWN_PASSWORD, 2, OWN_PASSWORD);
        let own = own.await;
        self.p.t.run_secs(2).await;
        for (one, right) in [&shared, &own].into_iter().zip(RIGHT) {
            one.meter.set(|m| m.password = right.into());
        }
        self.p.t.run_secs(15).await;
        let to = [of_account(&account), of_meter(own.device)];
        for ((to, wrong), right) in to.iter().zip(WRONG).zip(RIGHT) {
            self.new_password(to, wrong, right).await;
        }
        self.p.t.run_secs(2).await;
        for row in self.p.rows().await {
            assert_eq!(row["password_needed"], false, "the new one is in use");
        }
    }
}

fn typed(more: &[&'static str]) -> Vec<&'static str> {
    [&[TAPO_PASSWORD, OWN_PASSWORD], &RIGHT[..], &WRONG, more].concat()
}

#[laravel::test(app = on_its_own_file)]
async fn f022_as2_9_a_saved_password_is_never_shown(app: Application) {
    let logs = Logs::default();
    let _capture = logs.capture();
    let mut search = Search::new(&app, logs).await;
    search.passwords_change().await;
    search.finds_none_of(&typed(&[])).await;
}

/// The same with the passwords typed when a meter is added: with a new account, with its own, and
/// with a new one for an account whose saved password is refused.
#[laravel::test(app = on_its_own_file)]
async fn f022_sc008_no_password_is_found_anywhere(app: Application) {
    const LOGIN: &str = "new-login@example.test";
    let logs = Logs::default();
    let _capture = logs.capture();
    let mut search = Search::new(&app, logs).await;
    search.passwords_change().await;

    let lan = search.p.t.lan.clone();
    lan.add(&ip(3), MeterState::new(&mac(3), LOGIN, ADDED[0]));
    lan.add(&ip(4), MeterState::of(FAKE_OWN_PASSWORD, &mac(4), ADDED[1]));
    let late = search.p.account("late@example.test").await;
    lan.add(&ip(5), MeterState::new(&mac(5), &late.username, ADDED[2]));

    let account = late.id.to_string();
    for (n, who, wrong, right) in [
        (3, Some(("username", LOGIN)), NEVER[0], ADDED[0]),
        (4, None, NEVER[1], ADDED[1]),
        (
            5,
            Some(("account_id", account.as_str())),
            NEVER[0],
            ADDED[2],
        ),
    ] {
        for (password, status) in [(wrong, 422), (right, 201)] {
            let sign_in: Vec<_> = who.into_iter().chain([("password", password)]).collect();
            search.add(n, &sign_in, status).await;
        }
        let added = Meter::query().filter(Meter::mac.eq(mac(n)));
        assert!(added.exists().await.unwrap(), "meter {n} is added");
    }
    search.p.t.run_secs(2).await;
    let more = [&ADDED[..], &NEVER].concat();
    search.finds_none_of(&typed(&more)).await;
}
