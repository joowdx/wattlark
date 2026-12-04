//! The plug's web server: one request per connection, answered by the KLAP or TPAP side.

use std::sync::{Arc, Mutex};

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

use super::{Inner, Kind, klap, tpap};

pub(crate) struct Request {
    pub path: String,
    pub query: String,
    pub cookie: Option<String>,
    pub content_type: Option<String>,
    pub body: Vec<u8>,
}

pub(crate) enum Response {
    Answer {
        status: u16,
        headers: Vec<(&'static str, String)>,
        body: Vec<u8>,
    },
    /// Never answers, as a plug that hangs.
    Silent,
}

impl Response {
    pub fn status(status: u16) -> Self {
        Self::Answer {
            status,
            headers: vec![],
            body: vec![],
        }
    }

    pub fn ok(body: impl Into<Vec<u8>>) -> Self {
        Self::Answer {
            status: 200,
            headers: vec![],
            body: body.into(),
        }
    }

    pub fn json(body: impl Into<String>) -> Self {
        Self::Answer {
            status: 200,
            headers: vec![("content-type", "application/json".into())],
            body: body.into().into_bytes(),
        }
    }
}

pub(crate) async fn serve(listener: std::net::TcpListener, inner: Arc<Mutex<Inner>>) {
    listener.set_nonblocking(true).unwrap();
    let listener = TcpListener::from_std(listener).unwrap();
    while let Ok((stream, _)) = listener.accept().await {
        tokio::spawn(connection(stream, inner.clone()));
    }
}

async fn connection(mut stream: TcpStream, inner: Arc<Mutex<Inner>>) {
    let Some(request) = read(&mut stream).await else {
        return;
    };
    let response = {
        let mut inner = inner.lock().unwrap();
        if inner.state.cut {
            return;
        }
        let path = if request.query.is_empty() {
            request.path.clone()
        } else {
            format!("{}?seq={{seq}}", request.path)
        };
        inner.log.paths.push(path);
        let content_type = request.content_type.clone().unwrap_or_default();
        inner.log.content_types.push(content_type);
        if inner.state.scenario == "silent" {
            Response::Silent
        } else {
            match inner.kind {
                Kind::Klap => klap::handle(&mut inner, &request),
                Kind::Tpap => tpap::handle(&mut inner, &request),
            }
        }
    };
    let Response::Answer {
        status,
        headers,
        body,
    } = response
    else {
        std::future::pending::<()>().await;
        return;
    };
    let mut head = format!(
        "HTTP/1.1 {status} X\r\ncontent-length: {}\r\nconnection: close\r\n",
        body.len()
    );
    for (name, value) in headers {
        head.push_str(&format!("{name}: {value}\r\n"));
    }
    head.push_str("\r\n");
    let _ = stream.write_all(head.as_bytes()).await;
    let _ = stream.write_all(&body).await;
    let _ = stream.shutdown().await;
}

async fn read(stream: &mut TcpStream) -> Option<Request> {
    let mut buf = Vec::new();
    let end = loop {
        if let Some(i) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            break i + 4;
        }
        let mut chunk = [0u8; 4096];
        let n = stream.read(&mut chunk).await.ok()?;
        if n == 0 {
            return None;
        }
        buf.extend_from_slice(&chunk[..n]);
    };
    let head = String::from_utf8_lossy(&buf[..end]).to_string();
    let mut lines = head.split("\r\n");
    let target = lines.next()?.split(' ').nth(1)?.to_string();
    let header = |name: &str| {
        head.split("\r\n").skip(1).find_map(|line| {
            let (k, v) = line.split_once(':')?;
            k.trim()
                .eq_ignore_ascii_case(name)
                .then(|| v.trim().to_string())
        })
    };
    let length: usize = header("content-length")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    let mut body = buf[end..].to_vec();
    while body.len() < length {
        let mut chunk = [0u8; 4096];
        let n = stream.read(&mut chunk).await.ok()?;
        if n == 0 {
            return None;
        }
        body.extend_from_slice(&chunk[..n]);
    }
    let (path, query) = target.split_once('?').unwrap_or((&target, ""));
    Some(Request {
        path: path.into(),
        query: query.into(),
        cookie: header("cookie"),
        content_type: header("content-type"),
        body,
    })
}
