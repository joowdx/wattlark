//! 023 US2: what the real program writes about the setup code when it starts. Its output goes to a
//! file, as with launchd.

use std::fs::{self, File};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use tempfile::TempDir;

/// A computer with the program's data and the file its output goes to.
struct MiniPc(TempDir);

/// The program while it runs; stopped when dropped, also when a test fails.
struct Running {
    program: Child,
    port: u16,
}

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.program.kill();
        let _ = self.program.wait();
    }
}

impl MiniPc {
    fn new() -> Self {
        let pc = Self(tempfile::tempdir().unwrap());
        let done = pc.command("info").args(["migrate", "--force"]).status();
        assert!(done.unwrap().success(), "{}", pc.output());
        pc
    }

    fn command(&self, log_level: &str) -> Command {
        let file = |name: &str| self.0.path().join(name).display().to_string();
        let output = File::options()
            .create(true)
            .append(true)
            .open(file("output.log"))
            .unwrap();
        let mut command = Command::new(env!("CARGO_BIN_EXE_wattlark"));
        command
            .current_dir(self.0.path())
            .envs([
                ("APP_KEY", format!("base64:{}=", "A".repeat(43))),
                ("DB_CONNECTION", "sqlite".to_owned()),
                ("SESSION_DRIVER", "memory".to_owned()),
                ("CACHE_STORE", "memory".to_owned()),
                (
                    "DATABASE_URL",
                    format!("sqlite://{}?mode=rwc", file("w.db")),
                ),
                ("WATTLARK_DATA", self.0.path().display().to_string()),
                ("WATTLARK_KEY", file("master.key")),
                ("WATTLARK_LOCK", file("w.lock")),
                ("WATTLARK_TLS_PORT", "0".to_owned()),
                ("LOG_LEVEL", log_level.to_owned()),
            ])
            .stdin(Stdio::null())
            .stdout(output.try_clone().unwrap())
            .stderr(output);
        command
    }

    fn start(&self, log_level: &str) -> Running {
        let free = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = free.local_addr().unwrap().port();
        drop(free);
        let mut command = self.command(log_level);
        command.args(["serve", "--host", "127.0.0.1", "--port", &port.to_string()]);
        let running = Running {
            program: command.spawn().unwrap(),
            port,
        };
        let deadline = Instant::now() + Duration::from_secs(30);
        while TcpStream::connect(("127.0.0.1", port)).is_err() {
            assert!(Instant::now() < deadline, "no server: {}", self.output());
            std::thread::sleep(Duration::from_millis(50));
        }
        running
    }

    fn output(&self) -> String {
        fs::read_to_string(self.0.path().join("output.log")).unwrap_or_default()
    }

    fn codes(&self) -> Vec<String> {
        self.output()
            .lines()
            .filter_map(|line| line.trim().strip_prefix("SETUP CODE: "))
            .map(str::to_owned)
            .collect()
    }
}

impl Running {
    fn set_up(&self, code: &str) -> (u16, Value) {
        let body =
            json!({ "setup_code": code, "username": "owner", "password": "a-long-enough-pw" })
                .to_string();
        let mut stream = TcpStream::connect(("127.0.0.1", self.port)).unwrap();
        write!(
            stream,
            "POST /api/setup HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\
             Accept: application/json\r\nContent-Type: application/json\r\n\
             Content-Length: {}\r\n\r\n{body}",
            body.len()
        )
        .unwrap();
        let mut answer = String::new();
        stream.read_to_string(&mut answer).unwrap();
        let status = answer.split(' ').nth(1).unwrap().parse().unwrap();
        let from = answer.find('{').unwrap_or(answer.len());
        let to = answer.rfind('}').map_or(answer.len(), |at| at + 1);
        (
            status,
            serde_json::from_str(&answer[from..to]).unwrap_or_default(),
        )
    }
}

#[test]
fn f023_as2_1_the_output_shows_the_code_and_what_it_is_for() {
    let pc = MiniPc::new();
    assert_eq!(pc.codes().len(), 0, "a command made a code");
    let running = pc.start("off");
    assert_eq!(pc.codes().len(), 1, "{}", pc.output());
    let output = pc.output();
    assert!(output.contains("enter this code on the setup page"));
    let address = format!("http://<its IP address>:{}/", running.port);
    assert!(output.contains(&address), "{output}");
}

#[test]
fn f023_as2_4_a_new_start_ends_the_old_code() {
    let pc = MiniPc::new();
    drop(pc.start("info"));
    let running = pc.start("info");
    let codes = pc.codes();
    assert_eq!(codes.len(), 2, "{}", pc.output());
    assert!(codes[0] != codes[1], "the same code after a restart");
    let (status, body) = running.set_up(&codes[0]);
    assert_eq!((status, &body["error"]), (403, &json!("bad_setup_code")));
    assert_eq!(running.set_up(&codes[1]).0, 201);
}

#[test]
fn f023_as2_6_with_an_owner_no_code_is_shown() {
    let pc = MiniPc::new();
    let running = pc.start("info");
    let code = pc.codes().pop().unwrap();
    assert_eq!(running.set_up(&code).0, 201);
    drop(running);

    let _again = pc.start("info");
    assert_eq!(pc.codes().len(), 1, "a code though there is an owner");
}

#[test]
fn f023_as2_5_the_code_can_be_read_again_later() {
    let pc = MiniPc::new();
    drop(pc.start("info"));
    let running = pc.start("info");
    let read = pc.codes().pop().unwrap();
    running.set_up("AAAA-AAAA");
    let again = pc.codes().pop().unwrap();
    assert!(read == again, "the output lost the code");
    assert_eq!(running.set_up(&again).0, 201);
}
