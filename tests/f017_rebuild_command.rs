//! 017 US3: `wattlark:rebuild` as the owner runs it.

#[path = "f017_common/rebuild.rs"]
mod common;

use std::fs::{self, Permissions};
use std::io::{Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use app::support::instance_lock::InstanceLock;
use app::support::now_ms;
use common::on_file::PROGRAM;
use common::tablet::f013::{self as f013_common, MINUTE, SECOND_TOKEN, f010::PHONE_TOKEN};
use common::{ACCOUNT_PASSWORD, Computer, LOST_TOKEN, busy_shop, count, files, older_shop};
use common::{run, texts};

const QUESTION: &str = "Rebuild the shop's data now?";
const FOR_ANA: &str = "SELECT u.username FROM audit_log a JOIN users u ON u.id = a.actor_user_id
                       WHERE a.entity = 'shop' LIMIT 1";

const ENTER: &str = "\r";
const ESCAPE: &str = "\x1b";

/// What the program said and how it ended.
struct Said {
    out: String,
    code: i32,
}

/// The command where nobody can be asked.
fn unattended(shop: &Computer, options: &[&str]) -> Said {
    let mut command = shop.command(PROGRAM);
    command.arg("wattlark:rebuild").args(options);
    said(&command.stdin(Stdio::null()).output().unwrap())
}

fn said(output: &Output) -> Said {
    let (out, err) = (&output.stdout, &output.stderr);
    Said {
        out: String::from_utf8_lossy(out).into_owned() + &String::from_utf8_lossy(err),
        code: output.status.code().unwrap(),
    }
}

/// The command on a terminal, where the owner presses `key` at the question.
fn asked(shop: &Computer, key: &str) -> Said {
    let mut command: Command = shop.command("script");
    command.args(["-q", "/dev/null", PROGRAM, "wattlark:rebuild"]);
    command.env("TERM", "xterm").env("COLUMNS", "200");
    let command = command.stdin(Stdio::piped()).stdout(Stdio::piped());
    let mut running = command.spawn().unwrap();
    let mut out = Vec::new();
    let mut screen = running.stdout.take().unwrap();
    let mut keys = running.stdin.take();
    let mut read = [0; 4096];
    loop {
        let n = screen.read(&mut read).unwrap();
        if n == 0 {
            break;
        }
        out.extend_from_slice(&read[..n]);
        if String::from_utf8_lossy(&out).contains(QUESTION)
            && let Some(mut keys) = keys.take()
        {
            keys.write_all(key.as_bytes()).unwrap();
            std::mem::forget(keys);
        }
    }
    Said {
        out: String::from_utf8_lossy(&out).into_owned(),
        code: running.wait().unwrap().code().unwrap(),
    }
}

/// All that the shop has, without the lock that a server leaves.
fn all(shop: &Computer) -> Vec<(PathBuf, Vec<u8>)> {
    let mut files = files(shop.data());
    files.retain(|(path, _)| path != Path::new("wattlark.lock"));
    files
}

fn nothing_changed(shop: &Computer, before: &[(PathBuf, Vec<u8>)], said: &Said, code: i32) {
    assert!(said.out.contains("Nothing was changed."), "{}", said.out);
    assert_eq!(said.code, code, "{}", said.out);
    assert!(all(shop) == before, "{}", said.out);
}

#[tokio::test]
async fn f017_as3_4_it_shows_what_goes_and_stays_and_the_answer_is_no_at_first() {
    let shop = busy_shop().await;
    let now = shop.app().scope(async || now_ms()).await;
    let seen = format!(
        "UPDATE phones SET last_seen_ms = {} WHERE name = 'Back tablet'",
        now - 26 * 60 * MINUTE
    );
    run(&shop.database(), &seen).await;
    let before = all(&shop);
    let said = asked(&shop, ENTER);
    nothing_changed(&shop, &before, &said, 0);
    let copy = shop.data().join("before-rebuild-");
    for shown in [
        ", 4 accounts, 3 devices, 4 machines, 5 meters, 8 items, 3 payment methods",
        "Stock: Detergent sachet 27, Softener 7, Starch 4 (set to 0: Bleach, was -2)",
        "Left out:  7 sales, 4 orders (2 in the queue), 2 shifts (1 open), 1 record to check,",
        "photos of receipts and services, readings, cycles, the change history",
        "Devices:   Back tablet, last seen ",
        "Counter phone, last seen ",
        ", nothing waiting, record 15 missing",
        "Lost tablet, removed, 2 records not sent",
        &format!("Copy:      {}", copy.display()),
    ] {
        assert!(said.out.contains(shown), "no {shown:?} in\n{}", said.out);
    }
}

#[tokio::test]
async fn f017_as3_6_no_or_escape_at_the_terminal_leaves_it() {
    let shop = busy_shop().await;
    let before = all(&shop);
    for key in ["n", ESCAPE] {
        nothing_changed(&shop, &before, &asked(&shop, key), 0);
    }
}

#[tokio::test]
async fn f017_as3_2_yes_at_the_terminal_does_it() {
    let shop = busy_shop().await;
    let said = asked(&shop, "y");
    assert_eq!(said.code, 0, "{}", said.out);
    assert!(said.out.contains("Start the server."), "{}", said.out);
    assert_eq!(count(&shop.database(), "sales").await, 0);
    assert_eq!(count(&shop.database(), "machines").await, 4);
}

#[tokio::test]
async fn f017_as3_5_with_yes_it_goes_on_by_itself_and_names_the_copy() {
    for shop in [busy_shop().await, older_shop().await] {
        let said = unattended(&shop, &["--yes"]);
        assert_eq!(said.code, 0, "{}", said.out);
        assert!(!said.out.contains(QUESTION));
        let copies = fs::read_dir(shop.data()).unwrap();
        let copy = copies
            .map(|entry| entry.unwrap().path())
            .find(|path| path.to_str().unwrap().contains("/before-rebuild-"));
        let copy = copy.unwrap();
        let end = format!(
            "The data from before is in {}.\nStart the server.\n",
            copy.display()
        );
        assert!(said.out.contains(&end), "{}", said.out);
        assert_eq!(count(&copy.join("wattlark.db"), "sales").await, 7);
        assert_eq!(count(&shop.database(), "sales").await, 0);
    }
}

/// Not even when the program tells its log everything.
#[tokio::test]
async fn f017_as3_5_no_password_token_or_key_is_shown() {
    let shop = busy_shop().await;
    let mut secrets = texts(
        &shop.database(),
        "SELECT password FROM users UNION ALL SELECT hex(token_hash) FROM phones
         UNION ALL SELECT hex(token_hash) FROM phone_sessions",
    )
    .await;
    secrets.extend([ACCOUNT_PASSWORD, PHONE_TOKEN, SECOND_TOKEN, LOST_TOKEN].map(str::to_owned));
    let key = fs::read(shop.data().join("master.key")).unwrap();
    secrets.push(String::from_utf8_lossy(&key).trim().to_owned());
    secrets.push(hex::encode(key));

    let mut command = shop.command(PROGRAM);
    command.args(["wattlark:rebuild", "--yes"]);
    let said = said(&command.env("RUST_LOG", "trace").output().unwrap());
    assert_eq!(said.code, 0, "{}", said.out);
    let shown = said.out.to_lowercase();
    for secret in secrets {
        assert!(!secret.is_empty());
        assert!(!shown.contains(&secret.to_lowercase()), "{secret}");
    }
}

#[tokio::test]
async fn f017_as3_6_where_nobody_can_answer_it_stops_without_a_yes() {
    for shop in [busy_shop().await, older_shop().await] {
        let before = all(&shop);
        let said = unattended(&shop, &[]);
        assert!(said.out.contains("--yes"), "{}", said.out);
        nothing_changed(&shop, &before, &said, 1);
    }
}

#[tokio::test]
async fn f017_as3_6_it_stops_while_the_server_runs() {
    let shop = busy_shop().await;
    let before = all(&shop);
    let server = InstanceLock::acquire(&shop.data().join("wattlark.lock")).unwrap();
    let said = unattended(&shop, &["--yes"]);
    drop(server);
    assert!(said.out.contains("Stop the server first."), "{}", said.out);
    nothing_changed(&shop, &before, &said, 1);
}

#[tokio::test]
async fn f017_as3_4_records_that_wait_stop_it_and_are_named() {
    let shop = busy_shop().await;
    let wait = "UPDATE phones SET waiting = 3 WHERE name = 'Counter phone'";
    run(&shop.database(), wait).await;
    let before = all(&shop);
    let said = unattended(&shop, &["--yes"]);
    let why = "Counter phone has 3 records that were not sent (last seen ";
    assert!(said.out.contains(why), "{}", said.out);
    nothing_changed(&shop, &before, &said, 1);
}

#[tokio::test]
async fn f017_as3_2_of_two_owners_it_wants_to_know_which() {
    let shop = busy_shop().await;
    let second = "UPDATE users SET role = 'owner', shop_id = NULL WHERE username = 'ana'";
    run(&shop.database(), second).await;
    let before = all(&shop);
    for (options, why) in [
        (
            &["--yes"][..],
            "Say which owner does it: --by ana or --by owner.",
        ),
        (&["--yes", "--by", "ben"], "No owner is called ben."),
    ] {
        let said = unattended(&shop, options);
        assert!(said.out.contains(why), "{}", said.out);
        nothing_changed(&shop, &before, &said, 1);
    }
    let said = unattended(&shop, &["--yes", "--by", "ana"]);
    assert_eq!(said.code, 0, "{}", said.out);
    assert_eq!(texts(&shop.database(), FOR_ANA).await, ["ana"]);
}

#[tokio::test]
async fn f017_as3_6_photos_that_are_left_are_named() {
    let shop = busy_shop().await;
    let photos = shop.data().join("receipt-photos");
    let of_shop = fs::read_dir(&photos).unwrap().next().unwrap().unwrap();
    fs::set_permissions(of_shop.path(), Permissions::from_mode(0o500)).unwrap();
    let said = unattended(&shop, &["--yes"]);
    fs::set_permissions(of_shop.path(), Permissions::from_mode(0o700)).unwrap();
    assert_eq!(said.code, 0, "{}", said.out);
    assert!(said.out.contains(photos.to_str().unwrap()), "{}", said.out);
    assert!(said.out.contains("Start the server."), "{}", said.out);
    assert!(!said.out.contains("Nothing was changed."), "{}", said.out);
}
