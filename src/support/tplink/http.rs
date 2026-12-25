//! A one-POST-per-connection HTTP/1.1 client for meters on the LAN. The framework's client needs
//! a running application, and the driver also runs in scans and tests without one.

use rustls::pki_types::ServerName;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::TcpStream;

use super::tls;
use crate::services::DriverError;

trait Stream: AsyncRead + AsyncWrite + Unpin + Send {}

impl<S: AsyncRead + AsyncWrite + Unpin + Send> Stream for S {}

pub struct Reply {
    pub status: u16,
    pub set_cookies: Vec<String>,
    pub body: Vec<u8>,
}

impl Reply {
    pub fn ok(&self) -> bool {
        (200..300).contains(&self.status)
    }
}

/// Where a POST failed, as reqwest tells them apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpError {
    Connect,
    Request,
    Body,
}

impl HttpError {
    pub fn at(self, url: &str) -> DriverError {
        match self {
            Self::Connect | Self::Request => {
                DriverError::Unreachable(format!("error sending request for url ({url})"))
            }
            Self::Body => {
                DriverError::Protocol(format!("request or response body error for url ({url})"))
            }
        }
    }
}

/// POSTs `body` to `url` (`http[s]://host[:port]/path`) and reads the whole answer.
pub async fn post(url: &str, headers: &[(&str, &str)], body: &[u8]) -> Result<Reply, HttpError> {
    let (secure, rest) = match url.strip_prefix("https://") {
        Some(rest) => (true, rest),
        None => (
            false,
            url.strip_prefix("http://").ok_or(HttpError::Request)?,
        ),
    };
    let (authority, path) = rest.split_at(rest.find('/').unwrap_or(rest.len()));
    let path = if path.is_empty() { "/" } else { path };
    let (host, port) = match authority.rsplit_once(':') {
        Some((host, port)) => (host, port.parse().map_err(|_| HttpError::Request)?),
        None => (authority, if secure { 443 } else { 80u16 }),
    };

    let tcp = TcpStream::connect((host, port))
        .await
        .map_err(|_| HttpError::Connect)?;
    let mut stream: Box<dyn Stream> = if secure {
        let name = ServerName::try_from(host.trim_matches(['[', ']']).to_string())
            .map_err(|_| HttpError::Request)?;
        let tls = tls::connector().connect(name, tcp).await;
        Box::new(tls.map_err(|_| HttpError::Connect)?)
    } else {
        Box::new(tcp)
    };
    // As reqwest sends them: title-case names and no default port in Host. A P110's web server
    // misses a lowercase `content-length` and answers a TPAP login with its home page.
    let default_port = if secure { 443 } else { 80 };
    let host_header = if port == default_port {
        host
    } else {
        authority
    };
    let mut head = format!("POST {path} HTTP/1.1\r\n");
    for (name, value) in headers {
        head.push_str(&format!("{}: {value}\r\n", title_case(name)));
    }
    head.push_str(&format!(
        "Accept: */*\r\nHost: {host_header}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    ));
    let request = [head.as_bytes(), body].concat();
    stream
        .write_all(&request)
        .await
        .map_err(|_| HttpError::Request)?;

    let mut buf = Vec::new();
    let end = loop {
        if let Some(i) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            break i + 4;
        }
        if read_more(&mut stream, &mut buf).await? == 0 {
            return Err(HttpError::Request);
        }
    };
    let head = std::str::from_utf8(&buf[..end]).map_err(|_| HttpError::Request)?;
    let mut lines = head.split("\r\n");
    let status = lines
        .next()
        .and_then(|l| l.split(' ').nth(1))
        .and_then(|s| s.parse().ok())
        .ok_or(HttpError::Request)?;
    let mut length = None;
    let mut chunked = false;
    let mut set_cookies = Vec::new();
    for line in lines {
        let Some((name, value)) = line.split_once(':') else {
            continue;
        };
        let value = value.trim();
        match name.trim().to_ascii_lowercase().as_str() {
            "content-length" => length = Some(value.parse().map_err(|_| HttpError::Request)?),
            "transfer-encoding" => chunked = value.eq_ignore_ascii_case("chunked"),
            "set-cookie" => set_cookies.push(value.to_string()),
            _ => {}
        }
    }

    let mut body = buf.split_off(end);
    if chunked {
        body = read_chunked(&mut stream, body).await?;
    } else if let Some(length) = length {
        while body.len() < length {
            if read_more(&mut stream, &mut body).await? == 0 {
                return Err(HttpError::Body);
            }
        }
        body.truncate(length);
    } else {
        while read_more(&mut stream, &mut body).await? > 0 {}
    }
    Ok(Reply {
        status,
        set_cookies,
        body,
    })
}

async fn read_more(stream: &mut Box<dyn Stream>, buf: &mut Vec<u8>) -> Result<usize, HttpError> {
    let mut chunk = [0u8; 8192];
    let n = stream.read(&mut chunk).await.map_err(|_| HttpError::Body)?;
    buf.extend_from_slice(&chunk[..n]);
    Ok(n)
}

async fn read_chunked(
    stream: &mut Box<dyn Stream>,
    mut raw: Vec<u8>,
) -> Result<Vec<u8>, HttpError> {
    let mut body = Vec::new();
    loop {
        let line_end = loop {
            if let Some(i) = raw.windows(2).position(|w| w == b"\r\n") {
                break i;
            }
            if read_more(stream, &mut raw).await? == 0 {
                return Err(HttpError::Body);
            }
        };
        let size = std::str::from_utf8(&raw[..line_end])
            .ok()
            .and_then(|l| usize::from_str_radix(l.split(';').next()?.trim(), 16).ok())
            .ok_or(HttpError::Body)?;
        raw.drain(..line_end + 2);
        if size == 0 {
            return Ok(body);
        }
        while raw.len() < size + 2 {
            if read_more(stream, &mut raw).await? == 0 {
                return Err(HttpError::Body);
            }
        }
        body.extend_from_slice(&raw[..size]);
        raw.drain(..size + 2);
    }
}

/// `content-type` → `Content-Type`.
fn title_case(name: &str) -> String {
    name.split('-')
        .map(|word| {
            let mut chars = word.chars();
            chars.next().map_or_else(String::new, |first| {
                first.to_ascii_uppercase().to_string() + &chars.as_str().to_ascii_lowercase()
            })
        })
        .collect::<Vec<_>>()
        .join("-")
}
