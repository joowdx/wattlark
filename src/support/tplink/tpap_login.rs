//! TPAP's plain-JSON exchanges: the discover announcement and each SPAKE2+ login step.

use std::net::SocketAddr;
use std::time::Duration;

use serde_json::Value;
use tokio::net::UdpSocket;

use super::discovery;
use super::errors::{device_error, empty_result, http_error, sorted_json, unsupported_tpap};
use super::http::{self, HttpError};
use super::tpap::serde;
use crate::services::DriverError;

const DISCOVER: &str = r#"{"method":"login","params":{"sub_method":"discover"}}"#;

/// How the device takes TPAP: from its answer at `http://{ip}/`, else from the announcement it
/// sends back to a discovery probe on `announce_port`. A P110 in TPAP mode answers the HTTP
/// discover with a web page, so only the announcement tells. `None` when it does not speak TPAP.
pub(super) async fn discover(ip: &str, announce_port: u16) -> Result<Option<Info>, DriverError> {
    match over_http(ip).await? {
        Some(info) => Ok(Some(info)),
        None => announced(ip, announce_port).await,
    }
}

const ANNOUNCE_WAIT: Duration = Duration::from_millis(800);

async fn announced(ip: &str, port: u16) -> Result<Option<Info>, DriverError> {
    let host = ip.rsplit_once(':').map_or(ip, |(host, _)| host);
    let Ok(to) = format!("{host}:{port}").parse::<SocketAddr>() else {
        return Ok(None);
    };
    // Connected, so a host with nothing on the port refuses at once instead of timing out.
    let Ok(socket) = UdpSocket::bind("0.0.0.0:0").await else {
        return Ok(None);
    };
    if socket.connect(to).await.is_err() {
        return Ok(None);
    }
    let mut buf = [0u8; 2048];
    for serial in 1..=3 {
        if socket.send(&discovery::probe(serial)).await.is_err() {
            return Ok(None);
        }
        let deadline = tokio::time::Instant::now() + ANNOUNCE_WAIT;
        loop {
            let n = match tokio::time::timeout_at(deadline, socket.recv(&mut buf)).await {
                Err(_) => break,
                Ok(Err(_)) => return Ok(None),
                Ok(Ok(n)) => n,
            };
            let Some(message) = discovery::parse_reply(&buf[..n]) else {
                continue;
            };
            return match &message["result"]["tpap"] {
                tpap @ Value::Object(_) => Info::from_announcement(tpap).map(Some),
                _ => Ok(None),
            };
        }
    }
    tracing::info!(device = host, "no TPAP announcement on the discovery port");
    Ok(None)
}

async fn over_http(ip: &str) -> Result<Option<Info>, DriverError> {
    let url = format!("http://{ip}/");
    let reply = match http::post(
        &url,
        &[("content-type", "application/json")],
        DISCOVER.as_bytes(),
    )
    .await
    {
        Err(HttpError::Connect) => return Err(HttpError::Connect.at(&url)),
        Err(e) => return not_offered(&url, &format!("{e:?}")),
        Ok(reply) if !reply.ok() => return not_offered(&url, &format!("HTTP {}", reply.status)),
        Ok(reply) => reply,
    };
    let Ok(answer) = serde_json::from_slice::<Value>(&reply.body) else {
        return not_offered(&url, "the answer is not JSON");
    };
    match answer["error_code"].as_i64() {
        Some(-2101) => return Err(device_error(-2101)),
        Some(0) => {}
        code => return not_offered(&url, &format!("error_code {code:?}")),
    }
    match &answer["result"]["tpap"] {
        tpap @ Value::Object(_) => Info::from_announcement(tpap).map(Some),
        _ => not_offered(&url, "no `tpap` in the answer"),
    }
}

fn not_offered(url: &str, why: &str) -> Result<Option<Info>, DriverError> {
    tracing::info!(%url, why, "TPAP not offered");
    Ok(None)
}

pub(super) struct Info {
    tls: i64,
    port: u16,
    pake: Vec<i64>,
}

impl Info {
    /// serde's reading: tls, pake and dac default when missing, port is required.
    fn from_announcement(tpap: &Value) -> Result<Self, DriverError> {
        let unsupported = || unsupported_tpap(&format!("tpap: {}", sorted_json(tpap)));
        let int_or_zero = |key: &str| match tpap.get(key) {
            None => Some(0),
            Some(v) => v.as_i64(),
        };
        let pake = match tpap.get("pake") {
            None => Some(vec![]),
            Some(Value::Array(items)) => items.iter().map(Value::as_i64).collect(),
            Some(_) => None,
        };
        let port = tpap["port"].as_i64().and_then(|p| u16::try_from(p).ok());
        match (int_or_zero("tls"), int_or_zero("dac"), pake, port) {
            (Some(tls), Some(_), Some(pake), Some(port)) => Ok(Self { tls, port, pake }),
            _ => Err(unsupported()),
        }
    }

    /// `http://` or, for `tls: 1`, `https://` and the address, with the announced port unless
    /// the address names one.
    pub(super) fn url(&self, ip: &str) -> Result<String, DriverError> {
        let scheme = match self.tls {
            0 => "http",
            1 => "https",
            tls => return Err(unsupported_tpap(&format!("tls: {tls}"))),
        };
        let has_port = ip
            .rsplit_once(':')
            .is_some_and(|(_, p)| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()));
        Ok(if has_port {
            format!("{scheme}://{ip}")
        } else {
            format!("{scheme}://{ip}:{}", self.port)
        })
    }

    pub(super) fn passcode_type(&self) -> Result<&'static str, DriverError> {
        if self.pake.contains(&2) && !self.pake.contains(&0) {
            return Ok("userpw");
        }
        let list: Vec<String> = self.pake.iter().map(i64::to_string).collect();
        Err(unsupported_tpap(&format!("pake: [{}]", list.join(", "))))
    }
}

/// One login step: POST `body` to `{url}/` and return its result.
pub(super) async fn step(url: &str, sub_method: &str, body: &str) -> Result<Value, DriverError> {
    let url = format!("{url}/");
    let reply = http::post(
        &url,
        &[("content-type", "application/json")],
        body.as_bytes(),
    )
    .await
    .map_err(|e| e.at(&url))?;
    if !reply.ok() {
        return Err(http_error(reply.status, &format!("{sub_method} failed")));
    }
    let answer: Value = serde_json::from_slice(&reply.body).unwrap_or_default();
    let Some(code) = answer["error_code"].as_i64().filter(|_| answer.is_object()) else {
        return Err(DriverError::Protocol(format!(
            "error decoding response body for url ({url})"
        )));
    };
    if code != 0 {
        tracing::warn!(%url, sub_method, code, "the meter refused a TPAP login step");
        return Err(device_error(code));
    }
    match &answer["result"] {
        Value::Null => Err(empty_result()),
        Value::Object(_) => Ok(answer["result"].clone()),
        _ => Err(serde(&format!(
            "invalid type: expected the {sub_method} result"
        ))),
    }
}
