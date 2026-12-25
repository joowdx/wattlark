//! A one-request-per-connection HTTP/1.1 client for meters on the LAN. The framework's client
//! needs a running application, and the drivers also run in scans and tests without one.

mod tls;

use std::io::ErrorKind;
use std::time::Duration;

use rustls::pki_types::ServerName;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, Take};
use tokio::net::TcpStream;
use tokio::time::{Instant, timeout_at};

use crate::services::DriverError;

/// The longest answer that is read, with its head.
pub const LONGEST: u64 = 64 * 1024;

trait Stream: AsyncRead + AsyncWrite + Unpin + Send {}

impl<S: AsyncRead + AsyncWrite + Unpin + Send> Stream for S {}

type Answer = Take<Box<dyn Stream>>;

#[derive(Debug)]
pub struct Reply {
    pub status: u16,
    /// As the meter sent them, names in lower case.
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl Reply {
    pub fn ok(&self) -> bool {
        (200..300).contains(&self.status)
    }

    /// Every value of the header `name`, which is in lower case.
    pub fn values<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a str> {
        let named = self.headers.iter().filter(move |(n, _)| n == name);
        named.map(|(_, value)| value.as_str())
    }
}

/// Where a request failed, as reqwest tells them apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpError {
    /// The address is there, but nobody listens at the port.
    Refused,
    Connect,
    /// No connection in time.
    ConnectTimeout,
    Request,
    /// Connected, but the line broke before the head of an answer.
    Reset,
    Body,
    /// Connected, but no whole answer in time.
    AnswerTimeout,
}

impl HttpError {
    pub fn never_connected(self) -> bool {
        matches!(self, Self::Refused | Self::Connect | Self::ConnectTimeout)
    }

    pub fn at(self, url: &str) -> DriverError {
        match self {
            Self::Refused | Self::Connect | Self::Request => {
                DriverError::Unreachable(format!("error sending request for url ({url})"))
            }
            Self::Reset | Self::Body => {
                DriverError::Protocol(format!("request or response body error for url ({url})"))
            }
            Self::ConnectTimeout | Self::AnswerTimeout => DriverError::Timeout,
        }
    }
}

/// GETs `url` (`http[s]://host[:port]/path`) and reads the whole answer within `time`.
pub async fn get(url: &str, headers: &[(&str, &str)], time: Duration) -> Result<Reply, HttpError> {
    let deadline = Instant::now() + time;
    let target = Target::of(url)?;
    let stream = timeout_at(deadline, target.connect())
        .await
        .map_err(|_| HttpError::ConnectTimeout)??;
    let request = target.head("GET", headers, "");
    timeout_at(deadline, exchange(stream, request.as_bytes()))
        .await
        .map_err(|_| HttpError::AnswerTimeout)?
}

/// POSTs `body` to `url` and reads the whole answer. The caller limits the time of its exchange.
pub async fn post(url: &str, headers: &[(&str, &str)], body: &[u8]) -> Result<Reply, HttpError> {
    let target = Target::of(url)?;
    let stream = target.connect().await?;
    let length = format!("Content-Length: {}\r\n", body.len());
    let head = target.head("POST", headers, &length);
    exchange(stream, &[head.as_bytes(), body].concat()).await
}

struct Target<'a> {
    secure: bool,
    authority: &'a str,
    host: &'a str,
    port: u16,
    path: &'a str,
}

impl<'a> Target<'a> {
    fn of(url: &'a str) -> Result<Self, HttpError> {
        let (secure, rest) = match url.strip_prefix("https://") {
            Some(rest) => (true, rest),
            None => (
                false,
                url.strip_prefix("http://").ok_or(HttpError::Request)?,
            ),
        };
        let (authority, path) = rest.split_at(rest.find('/').unwrap_or(rest.len()));
        let (host, port) = match authority.rsplit_once(':') {
            Some((host, port)) => (host, port.parse().map_err(|_| HttpError::Request)?),
            None => (authority, default_port(secure)),
        };
        Ok(Self {
            secure,
            authority,
            host,
            port,
            path: if path.is_empty() { "/" } else { path },
        })
    }

    async fn connect(&self) -> Result<Box<dyn Stream>, HttpError> {
        let tcp = TcpStream::connect((self.host, self.port))
            .await
            .map_err(|e| match e.kind() {
                ErrorKind::ConnectionRefused => HttpError::Refused,
                _ => HttpError::Connect,
            })?;
        if !self.secure {
            return Ok(Box::new(tcp));
        }
        let name = ServerName::try_from(self.host.trim_matches(['[', ']']).to_string())
            .map_err(|_| HttpError::Request)?;
        let tls = tls::connector().connect(name, tcp).await;
        Ok(Box::new(tls.map_err(|_| HttpError::Connect)?))
    }

    /// As reqwest sends it: title-case names and no default port in Host. Some meters' web
    /// servers miss a lowercase `content-length` and answer a login with their home page.
    fn head(&self, method: &str, headers: &[(&str, &str)], length: &str) -> String {
        let host = if self.port == default_port(self.secure) {
            self.host
        } else {
            self.authority
        };
        let named: String = headers
            .iter()
            .map(|(name, value)| format!("{}: {value}\r\n", title_case(name)))
            .collect();
        format!(
            "{method} {} HTTP/1.1\r\n{named}Accept: */*\r\nHost: {host}\r\n{length}\
             Connection: close\r\n\r\n",
            self.path
        )
    }
}

fn default_port(secure: bool) -> u16 {
    if secure { 443 } else { 80 }
}

async fn exchange(mut stream: Box<dyn Stream>, request: &[u8]) -> Result<Reply, HttpError> {
    stream
        .write_all(request)
        .await
        .map_err(|_| HttpError::Request)?;
    let mut answer = stream.take(LONGEST + 1);

    let mut buf = Vec::new();
    let end = loop {
        if let Some(i) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            break i + 4;
        }
        let read = read_more(&mut answer, &mut buf).await;
        if read.map_err(|_| HttpError::Reset)? == 0 {
            return Err(HttpError::Request);
        }
    };
    let rest = buf.split_off(end);
    let (status, headers) = parse_head(&buf)?;
    let mut reply = Reply {
        status,
        headers,
        body: Vec::new(),
    };
    reply.body = read_body(&mut answer, &reply, rest).await?;
    Ok(reply)
}

fn parse_head(head: &[u8]) -> Result<(u16, Vec<(String, String)>), HttpError> {
    let head = std::str::from_utf8(head).map_err(|_| HttpError::Request)?;
    let mut lines = head.split("\r\n");
    let status = lines
        .next()
        .and_then(|l| l.split(' ').nth(1))
        .and_then(|s| s.parse().ok())
        .ok_or(HttpError::Request)?;
    let headers = lines
        .filter_map(|line| line.split_once(':'))
        .map(|(name, value)| (name.trim().to_ascii_lowercase(), value.trim().to_owned()))
        .collect();
    Ok((status, headers))
}

async fn read_body(
    answer: &mut Answer,
    reply: &Reply,
    mut body: Vec<u8>,
) -> Result<Vec<u8>, HttpError> {
    let encoding = reply.values("transfer-encoding").last();
    if encoding.is_some_and(|v| v.eq_ignore_ascii_case("chunked")) {
        return read_chunked(answer, body).await;
    }
    let Some(length) = reply.values("content-length").last() else {
        while read_more(answer, &mut body).await? > 0 {}
        return Ok(body);
    };
    let length: usize = length.parse().map_err(|_| HttpError::Request)?;
    while body.len() < length {
        if read_more(answer, &mut body).await? == 0 {
            return Err(HttpError::Body);
        }
    }
    body.truncate(length);
    Ok(body)
}

async fn read_more(answer: &mut Answer, buf: &mut Vec<u8>) -> Result<usize, HttpError> {
    let mut chunk = [0u8; 8192];
    let n = answer.read(&mut chunk).await.map_err(|_| HttpError::Body)?;
    if answer.limit() == 0 {
        return Err(HttpError::Body);
    }
    buf.extend_from_slice(&chunk[..n]);
    Ok(n)
}

async fn read_chunked(answer: &mut Answer, mut raw: Vec<u8>) -> Result<Vec<u8>, HttpError> {
    let mut body = Vec::new();
    loop {
        let line_end = loop {
            if let Some(i) = raw.windows(2).position(|w| w == b"\r\n") {
                break i;
            }
            if read_more(answer, &mut raw).await? == 0 {
                return Err(HttpError::Body);
            }
        };
        let size = std::str::from_utf8(&raw[..line_end])
            .ok()
            .and_then(|l| usize::from_str_radix(l.split(';').next()?.trim(), 16).ok())
            .filter(|size| *size as u64 <= LONGEST)
            .ok_or(HttpError::Body)?;
        raw.drain(..line_end + 2);
        if size == 0 {
            return Ok(body);
        }
        while raw.len() < size + 2 {
            if read_more(answer, &mut raw).await? == 0 {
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

#[cfg(test)]
mod tests;
