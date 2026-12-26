//! The meter's web server: one request per connection, answered by the KLAP or TPAP side.

use std::sync::{Arc, Mutex, OnceLock};

use rustls::ServerConfig;
use rustls::pki_types::{PrivateKeyDer, PrivatePkcs8KeyDer};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio_rustls::TlsAcceptor;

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
    /// Never answers, as a meter that hangs.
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
        let inner = inner.clone();
        tokio::spawn(async move {
            let mut first = [0u8; 1];
            // A TLS ClientHello opens with a handshake record (0x16); plain HTTP with "POST".
            if stream.peek(&mut first).await.ok() == Some(1) && first[0] == 0x16 {
                if let Ok(tls) = acceptor().accept(stream).await {
                    connection(tls, true, inner).await;
                }
            } else {
                connection(stream, false, inner).await;
            }
        });
    }
}

/// The meter's self-signed certificate, made for these tests only.
fn acceptor() -> TlsAcceptor {
    static CONFIG: OnceLock<Arc<ServerConfig>> = OnceLock::new();
    let config = CONFIG.get_or_init(|| {
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let cert = include_bytes!("tls_cert.der").to_vec().into();
        let key = PrivatePkcs8KeyDer::from(include_bytes!("tls_key.der").to_vec());
        let config = ServerConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(vec![cert], PrivateKeyDer::Pkcs8(key))
            .unwrap();
        Arc::new(config)
    });
    TlsAcceptor::from(config.clone())
}

async fn connection<S: AsyncRead + AsyncWrite + Unpin>(
    mut stream: S,
    tls: bool,
    inner: Arc<Mutex<Inner>>,
) {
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
        inner.log.tls.push(tls);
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

async fn read<S: AsyncRead + Unpin>(stream: &mut S) -> Option<Request> {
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
    // Case-sensitive, as a P110's web server reads them.
    let header = |name: &str| {
        head.split("\r\n").skip(1).find_map(|line| {
            let (k, v) = line.split_once(':')?;
            (k.trim() == name).then(|| v.trim().to_string())
        })
    };
    let length: usize = header("Content-Length")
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
        cookie: header("Cookie"),
        content_type: header("Content-Type"),
        body,
    })
}
