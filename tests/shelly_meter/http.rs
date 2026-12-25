//! The meter's web server: one request on each connection.

use std::sync::{Arc, Mutex};

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

use super::digest::Verdict;
use super::{Inner, Line, refusal};

const ABOUT: &str = "GET /shelly HTTP/1.1";
const STATUS_PATH: &str = "/rpc/Shelly.GetStatus";

struct Answer {
    status: &'static str,
    challenge: Option<String>,
    body: String,
}

impl Answer {
    fn new(status: &'static str, body: impl ToString) -> Self {
        Self {
            status,
            challenge: None,
            body: body.to_string(),
        }
    }

    fn bytes(&self) -> Vec<u8> {
        let challenge = self
            .challenge
            .as_ref()
            .map_or_else(String::new, |c| format!("WWW-Authenticate: {c}\r\n"));
        format!(
            "HTTP/1.1 {}\r\nServer: ShellyHTTP/1.0.0\r\nContent-Type: application/json\r\n\
             {challenge}Content-Length: {}\r\nConnection: close\r\n\r\n{}",
            self.status,
            self.body.len(),
            self.body
        )
        .into_bytes()
    }
}

pub(crate) async fn serve(listener: TcpListener, inner: Arc<Mutex<Inner>>) {
    while let Ok((stream, _)) = listener.accept().await {
        tokio::spawn(connection(stream, inner.clone()));
    }
}

async fn connection(mut stream: TcpStream, inner: Arc<Mutex<Inner>>) {
    let line = inner.lock().unwrap().state.line;
    if line == Line::Gone {
        return;
    }
    let Some(request) = read(&mut stream).await else {
        return;
    };
    if line == Line::Hangs {
        return std::future::pending().await;
    }
    let mut bytes = answer(&mut inner.lock().unwrap(), &request).bytes();
    if line == Line::CutsOff {
        bytes.truncate(bytes.len() - 20);
    }
    let _ = stream.write_all(&bytes).await;
    let _ = stream.shutdown().await;
}

async fn read(stream: &mut TcpStream) -> Option<String> {
    let mut request = Vec::new();
    while !request.ends_with(b"\r\n\r\n") {
        let mut chunk = [0u8; 4096];
        let n = stream.read(&mut chunk).await.ok().filter(|n| *n > 0)?;
        request.extend_from_slice(&chunk[..n]);
    }
    String::from_utf8(request).ok()
}

fn answer(inner: &mut Inner, request: &str) -> Answer {
    let mut lines = request.split("\r\n");
    let first = lines.next().unwrap_or_default();
    let sign_in = lines.find_map(|l| l.strip_prefix("Authorization: "));
    if sign_in.is_some() {
        let path = first.split(' ').nth(1).unwrap_or_default();
        *inner.log.signed.entry(path.into()).or_default() += 1;
    }
    if first == ABOUT {
        inner.log.about += 1;
        return Answer::new("200 OK", &inner.state.about);
    }
    if first != format!("GET {STATUS_PATH} HTTP/1.1") {
        inner.log.unlisted += 1;
        return Answer::new("404 Not Found", "Not Found");
    }
    inner.log.status += 1;
    status(inner, sign_in)
}

fn status(inner: &mut Inner, sign_in: Option<&str>) -> Answer {
    let state = &inner.state;
    if let Some(password) = &state.password {
        let realm = state.about["id"].as_str().unwrap_or_default();
        let nonce_for = state.nonce_for;
        let verdict = inner
            .sign_in
            .check(sign_in, STATUS_PATH, password, realm, nonce_for);
        match verdict {
            Verdict::Welcome => {}
            Verdict::Locked => return Answer::new("429 Too Many Requests", refusal()),
            Verdict::Challenge(challenge) => {
                inner.log.refused += 1;
                return Answer {
                    challenge: Some(challenge),
                    ..Answer::new("401 Unauthorized", refusal())
                };
            }
        }
    }
    if state.status.is_null() {
        return Answer::new("404 Not Found", "Not Found");
    }
    Answer::new("200 OK", &state.status)
}
