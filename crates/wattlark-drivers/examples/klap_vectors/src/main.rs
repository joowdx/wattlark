//! Generates tests/Fixtures/klap_vectors.json for the PHP Tapo port (tasks.md T059).
//!
//! `tapo` 0.13 keeps `KlapCipher`, the KLAP handshake and `AesDiscoveryQueryGenerator` private,
//! and draws its seeds and discovery key from the OS RNG. So the deterministic vectors come from
//! a copy of the crate's exact algorithm (functions marked "copied"), run with fixed seeds, the
//! fixed test credentials of tests/Support/Constants.php and a fixed RSA key.
//!
//! The copy is then proven byte-compatible with the real crate, over loopback only:
//! - the real `TapoDriver` (wattlark-drivers, so `tapo::ApiClient` underneath) logs in to a fake
//!   KLAP plug on 127.0.0.1 that speaks the copied algorithm, and reads info and meter data;
//! - each error scenario records the `DriverError` the real Rust driver returns;
//! - the real `TapoDiscoverer` sends its probe to a fake plug on 127.0.0.1:20002, whose bytes
//!   the copied probe generator reproduces from the probe's own serial and key.
//!
//! Nothing leaves the host. Run with:
//!   cargo run --offline --manifest-path crates/wattlark-drivers/examples/klap_vectors/Cargo.toml \
//!       -- tests/Fixtures/klap_vectors.json

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use aes::Aes128;
use aes::cipher::{BlockModeDecrypt, BlockModeEncrypt, KeyIvInit, block_padding};
use cbc::{Decryptor, Encryptor};
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream, UdpSocket};
use wattlark_core::Secret;
use wattlark_drivers::tapo::{TapoDiscoverer, TapoDriver};
use wattlark_drivers::{Credentials, Discoverer, DriverConfig, DriverError, PlugDriver};

/// tests/Support/Constants.php TAPO_LOGIN / TAPO_PASSWORD. Test values, never a real account.
const LOGIN: &str = "owner@example.com";
const PASSWORD: &str = "plug-Secret-7f3a9c";

const LOCAL_SEED: [u8; 16] = [
    0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f,
];
const REMOTE_SEED: [u8; 16] = [
    0xa0, 0xa1, 0xa2, 0xa3, 0xa4, 0xa5, 0xa6, 0xa7, 0xa8, 0xa9, 0xaa, 0xab, 0xac, 0xad, 0xae, 0xaf,
];
const COOKIE: &str = "TP_SESSIONID=0123456789ABCDEF0123456789ABCDEF";
const SET_COOKIE: &str = "TP_SESSIONID=0123456789ABCDEF0123456789ABCDEF;TIMEOUT=86400";

/// A fixed 1024-bit RSA public key, PKCS#1 PEM with LF endings, as the crate encodes its own.
const RSA_PEM: &str = "-----BEGIN RSA PUBLIC KEY-----
MIGJAoGBALx/ozqZ9Gpuznc/GshsYhAk18K6Ysea8FDBEIWt1kvRIrokMccXz6Lp
aBBGsuuyKDZZgt3UJnHUCF04krkjTgbzN8NIydJqVrs/x7LS9ayYbz3xHfJtR1d8
15ZssnnPJdwp8xxqZPUNLKNQURfhP0VnvB9VzdVoFcwAlxW+Tbt/AgMBAAE=
-----END RSA PUBLIC KEY-----
";
const SERIAL: [u8; 4] = [0x12, 0x34, 0x56, 0x78];

// ---------------------------------------------------------------------------------------------
// Copied from tapo-0.13.0/src/api/protocol/{crypto.rs, klap_protocol.rs, klap_cipher.rs}.

fn sha1(data: &[u8]) -> [u8; 20] {
    use sha1::{Digest, Sha1};
    let mut hasher = Sha1::new();
    hasher.update(data);
    hasher.finalize().into()
}

fn sha256(data: &[u8]) -> [u8; 32] {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(data);
    hasher.finalize().into()
}

/// klap_protocol.rs `handshake`.
fn auth_hash(username: &str, password: &str) -> [u8; 32] {
    sha256(&[sha1(username.as_bytes()), sha1(password.as_bytes())].concat())
}

/// klap_protocol.rs `handshake1`: what the device must answer after the remote seed.
fn handshake1_hash(local: &[u8], remote: &[u8], auth: &[u8]) -> [u8; 32] {
    sha256(&[local, remote, auth].concat())
}

/// klap_protocol.rs `handshake2`.
fn handshake2_payload(local: &[u8], remote: &[u8], auth: &[u8]) -> [u8; 32] {
    sha256(&[remote, local, auth].concat())
}

/// klap_cipher.rs `KlapCipher`, with `encrypt` split so a vector can pick its seq.
struct Cipher {
    key: [u8; 16],
    iv: [u8; 12],
    seq: i32,
    sig: [u8; 28],
}

impl Cipher {
    fn new(local: &[u8], remote: &[u8], user_hash: &[u8]) -> Self {
        let local_hash = [local, remote, user_hash].concat();
        let key_hash = sha256(&[b"lsk".as_slice(), &local_hash].concat());
        let iv_hash = sha256(&[b"iv".as_slice(), &local_hash].concat());
        let sig_hash = sha256(&[b"ldk".as_slice(), &local_hash].concat());
        let mut key = [0u8; 16];
        key.copy_from_slice(&key_hash[..16]);
        let mut iv = [0u8; 12];
        iv.copy_from_slice(&iv_hash[..12]);
        let seq = i32::from_be_bytes(iv_hash[28..].try_into().expect("4 bytes"));
        let mut sig = [0u8; 28];
        sig.copy_from_slice(&sig_hash[..28]);
        Self { key, iv, seq, sig }
    }

    fn iv_seq(&self, seq: i32) -> [u8; 16] {
        let mut iv_seq = [0u8; 16];
        iv_seq[..12].copy_from_slice(&self.iv);
        iv_seq[12..].copy_from_slice(&seq.to_be_bytes());
        iv_seq
    }

    /// `encrypt` at a given seq: signature then AES-128-CBC/PKCS#7 ciphertext.
    fn encrypt_at(&self, seq: i32, data: &[u8]) -> Vec<u8> {
        let encryptor = Encryptor::<Aes128>::new_from_slices(&self.key, &self.iv_seq(seq)).unwrap();
        let cipher_bytes = encryptor.encrypt_padded_vec::<block_padding::Pkcs7>(data);
        let signature = sha256(&[self.sig.as_slice(), &seq.to_be_bytes(), &cipher_bytes].concat());
        [signature.as_slice(), &cipher_bytes].concat()
    }

    fn decrypt(&self, seq: i32, body: &[u8]) -> String {
        let decryptor = Decryptor::<Aes128>::new_from_slices(&self.key, &self.iv_seq(seq)).unwrap();
        let plain = decryptor
            .decrypt_padded_vec::<block_padding::Pkcs7>(&body[32..])
            .expect("valid padding");
        String::from_utf8(plain).expect("utf-8")
    }
}

// Copied from tapo-0.13.0/src/api/discovery/aes_discovery_query_generator.rs `generate`, with the
// serial and key passed in instead of drawn from the RNG.
fn discovery_probe(serial: [u8; 4], public_pem: &str) -> Vec<u8> {
    let key_payload = json!({ "params": { "rsa_key": public_pem } });
    let key_payload_bytes = serde_json::to_vec(&key_payload).unwrap();
    discovery_packet(serial, 1, &key_payload_bytes)
}

fn discovery_packet(serial: [u8; 4], op_code: u16, payload: &[u8]) -> Vec<u8> {
    let version = 2u8;
    let msg_type = 0u8;
    let msg_size = payload.len() as u16;
    let flags = 17u8;
    let padding_byte = 0u8;
    let device_serial = u32::from_be_bytes(serial);
    let initial_crc = 0x5A6B7C8Di32;

    let mut query = vec![];
    query.extend_from_slice(&version.to_be_bytes());
    query.extend_from_slice(&msg_type.to_be_bytes());
    query.extend_from_slice(&op_code.to_be_bytes());
    query.extend_from_slice(&msg_size.to_be_bytes());
    query.extend_from_slice(&flags.to_be_bytes());
    query.extend_from_slice(&padding_byte.to_be_bytes());
    query.extend_from_slice(&device_serial.to_be_bytes());
    query.extend_from_slice(&initial_crc.to_be_bytes());
    query.extend_from_slice(payload);

    let mut hasher = crc32fast::Hasher::new();
    hasher.update(&query);
    let crc = hasher.finalize().to_be_bytes();
    query[12..16].copy_from_slice(&crc);
    query
}

// ---------------------------------------------------------------------------------------------
// Fixed plaintexts: the request strings `serde_json::to_string(&TapoRequest::…)` gives, and
// answers taken from the crate's own P110 KLAP fixture (tests/fixtures/smart/P110(UK)_1.0_1.4.8_KLAP.json),
// with the MAC of tests/Support/Constants.php PLUG_MAC.

const REQ_DEVICE_INFO: &str = r#"{"method":"get_device_info","params":null}"#;
const REQ_ENERGY: &str = r#"{"method":"get_emeter_data","params":null}"#;

fn device_info_result() -> Value {
    json!({
        "auto_off_remain_time": 0, "auto_off_status": "off", "avatar": "plug",
        "charging_status": "normal", "default_states": { "type": "last_states" },
        "device_id": "8000000000000000000000000000000000000110", "device_on": true,
        "fw_id": "00000000000000000000000000000000", "fw_ver": "1.4.8 Build 260804 Rel.045837",
        "has_set_location_info": true, "hw_id": "0123456789ABCDEF0123456789ABCDEF",
        "hw_ver": "1.0", "ip": "192.168.1.50", "lang": "en_US", "latitude": 515074,
        "longitude": -1278, "mac": "AA-BB-CC-DD-EE-01", "model": "P110M",
        "nickname": "U2ltdWxhdGVkIFBsdWc=", "oem_id": "FEDCBA9876543210FEDCBA9876543210",
        "on_time": 4321, "overcurrent_status": "normal", "power_protection_status": "normal",
        "region": "Europe/London", "rssi": -51, "signal_level": 2, "specs": "",
        "ssid": "U2ltdWxhdGVkIFdpLUZp", "time_diff": 0, "type": "SMART.TAPOPLUG"
    })
}

fn energy_result() -> Value {
    json!({ "current_ma": 1099, "voltage_mv": 240695, "power_mw": 234838, "energy_wh": 8725, "energy_mwh": 8725929 })
}

/// The KLAP firmware's answer to the TPAP `discover` (fixture `login.discover`): no `tpap`.
fn klap_discover_answer() -> Value {
    json!({ "error_code": 0, "result": { "sub_method": "discover", "tpap_preferred": false } })
}

/// A firmware with Third-Party Compatibility off answers with a `tpap` object (P110M TPAP fixture).
fn tpap_discover_answer() -> Value {
    json!({ "error_code": 0, "result": { "sub_method": "discover", "tpap_preferred": true,
        "mac": "AABBCCDDEE01", "tpap": { "tls": 0, "dac": 1, "noc": 1, "pake": [2], "port": 80 } } })
}

fn discovery_reply_json(encrypt_type: &str, http_port: u16, tpap: bool) -> Value {
    let mut v = json!({ "error_code": 0, "result": {
        "device_id": "0123456789abcdef0123456789abcdef", "device_model": "P110M(EU)",
        "device_type": "SMART.TAPOPLUG", "factory_default": false, "ip": "192.168.1.50",
        "is_support_iot_cloud": true, "mac": "AA-BB-CC-DD-EE-01",
        "mgt_encrypt_schm": { "encrypt_type": encrypt_type, "http_port": http_port,
            "is_support_https": false, "lv": 2 },
        "obd_src": "tplink", "owner": "0123456789ABCDEF0123456789ABCDEF",
        "protocol_version": 1, "tpap_preferred": tpap } });
    if tpap {
        v["result"]["tpap"] = json!({ "dac": 1, "noc": 1, "pake": [2], "port": 80, "tls": 0 });
    }
    v
}

// ---------------------------------------------------------------------------------------------
// A fake KLAP plug on loopback that speaks the copied algorithm.

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Ok,
    /// handshake1 answered 403 (what the crate turns into Unauthorized FORBIDDEN).
    Handshake1Forbidden,
    /// handshake1 answered 500.
    Handshake1Status500,
    /// The plug knows another password, so its handshake1 hash does not match.
    WrongPassword,
    /// handshake1 without the TP_SESSIONID cookie.
    NoCookie,
    /// handshake2 answered 403.
    Handshake2Forbidden,
    /// A request answered 403 (an expired session).
    RequestForbidden,
    /// A request answered 500.
    RequestStatus500,
    /// get_device_info answered with this device error code.
    DeviceCode(i64),
    /// get_device_info answered with error_code 0 and no result.
    EmptyResult,
    /// The device reports a MAC that does not parse.
    BadMac,
    /// The TPAP discover announces TPAP (Third-Party Compatibility off).
    Tpap,
    /// Accepts and never answers.
    Silent,
}

#[derive(Default)]
struct Log {
    local_seed: Option<Vec<u8>>,
    handshake2: Option<Vec<u8>>,
    handshake2_cookie: Option<String>,
    /// (seq, request body, decrypted plaintext, response body)
    requests: Vec<(i32, Vec<u8>, String, Vec<u8>)>,
    paths: Vec<String>,
}

struct Plug {
    mode: Mode,
    password: String,
    log: Mutex<Log>,
}

async fn start_plug(mode: Mode, password: &str) -> (String, Arc<Plug>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap().to_string();
    let plug = Arc::new(Plug {
        mode,
        password: password.to_string(),
        log: Mutex::new(Log::default()),
    });
    let p = plug.clone();
    tokio::spawn(async move {
        loop {
            let Ok((stream, _)) = listener.accept().await else { return };
            let p = p.clone();
            tokio::spawn(async move { serve(stream, p).await });
        }
    });
    (addr, plug)
}

async fn serve(mut stream: TcpStream, plug: Arc<Plug>) {
    let mut buf = Vec::new();
    loop {
        // Headers.
        let head_end = loop {
            if let Some(i) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                break i;
            }
            let mut chunk = [0u8; 4096];
            match stream.read(&mut chunk).await {
                Ok(0) | Err(_) => return,
                Ok(n) => buf.extend_from_slice(&chunk[..n]),
            }
        };
        let head = String::from_utf8_lossy(&buf[..head_end]).to_string();
        let mut lines = head.split("\r\n");
        let request_line = lines.next().unwrap_or_default().to_string();
        let headers: HashMap<String, String> = lines
            .filter_map(|l| l.split_once(':'))
            .map(|(k, v)| (k.trim().to_ascii_lowercase(), v.trim().to_string()))
            .collect();
        let len: usize = headers.get("content-length").and_then(|v| v.parse().ok()).unwrap_or(0);
        while buf.len() < head_end + 4 + len {
            let mut chunk = [0u8; 4096];
            match stream.read(&mut chunk).await {
                Ok(0) | Err(_) => return,
                Ok(n) => buf.extend_from_slice(&chunk[..n]),
            }
        }
        let body = buf[head_end + 4..head_end + 4 + len].to_vec();
        buf.drain(..head_end + 4 + len);
        let path = request_line.split(' ').nth(1).unwrap_or("/").to_string();
        plug.log.lock().unwrap().paths.push(path.clone());

        if plug.mode == Mode::Silent {
            tokio::time::sleep(Duration::from_secs(30)).await;
            return;
        }
        let (status, extra, out) = respond(&plug, &path, headers.get("cookie"), &body);
        let reason = match status {
            200 => "OK",
            403 => "Forbidden",
            404 => "Not Found",
            _ => "Internal Server Error",
        };
        let mut resp = format!("HTTP/1.1 {status} {reason}\r\nContent-Length: {}\r\n", out.len());
        for h in extra {
            resp.push_str(&h);
            resp.push_str("\r\n");
        }
        resp.push_str("\r\n");
        let mut bytes = resp.into_bytes();
        bytes.extend_from_slice(&out);
        if stream.write_all(&bytes).await.is_err() {
            return;
        }
    }
}

fn respond(plug: &Plug, path: &str, cookie: Option<&String>, body: &[u8]) -> (u16, Vec<String>, Vec<u8>) {
    let auth = auth_hash(LOGIN, &plug.password);
    let mut log = plug.log.lock().unwrap();
    if path == "/" {
        let answer = if plug.mode == Mode::Tpap { tpap_discover_answer() } else { klap_discover_answer() };
        return (200, vec!["Content-Type: application/json".into()], answer.to_string().into_bytes());
    }
    if path == "/app/handshake1" {
        match plug.mode {
            Mode::Handshake1Forbidden => return (403, vec![], vec![]),
            Mode::Handshake1Status500 => return (500, vec![], vec![]),
            _ => {}
        }
        log.local_seed = Some(body.to_vec());
        let hash = handshake1_hash(body, &REMOTE_SEED, &auth);
        let cookie = if plug.mode == Mode::NoCookie { vec![] } else { vec![format!("Set-Cookie: {SET_COOKIE}")] };
        return (200, cookie, [REMOTE_SEED.as_slice(), &hash].concat());
    }
    if path == "/app/handshake2" {
        log.handshake2 = Some(body.to_vec());
        log.handshake2_cookie = cookie.cloned();
        if plug.mode == Mode::Handshake2Forbidden {
            return (403, vec![], vec![]);
        }
        let local = log.local_seed.clone().unwrap();
        assert_eq!(body, handshake2_payload(&local, &REMOTE_SEED, &auth), "handshake2 payload");
        return (200, vec![], vec![]);
    }
    if let Some(seq) = path.strip_prefix("/app/request?seq=") {
        match plug.mode {
            Mode::RequestForbidden => return (403, vec![], vec![]),
            Mode::RequestStatus500 => return (500, vec![], vec![]),
            _ => {}
        }
        let seq: i32 = seq.parse().unwrap();
        let local = log.local_seed.clone().unwrap();
        let cipher = Cipher::new(&local, &REMOTE_SEED, &auth);
        // The crate signs its request the way the copy does.
        let expected_sig = sha256(&[cipher.sig.as_slice(), &seq.to_be_bytes(), &body[32..]].concat());
        assert_eq!(&body[..32], expected_sig.as_slice(), "request signature");
        let plain = cipher.decrypt(seq, body);
        let method = serde_json::from_str::<Value>(&plain).unwrap()["method"].as_str().unwrap().to_string();
        let answer = match (plug.mode, method.as_str()) {
            (Mode::DeviceCode(code), _) => json!({ "error_code": code }),
            (Mode::EmptyResult, _) => json!({ "error_code": 0 }),
            (Mode::BadMac, "get_device_info") => {
                let mut r = device_info_result();
                r["mac"] = json!("not-a-mac");
                json!({ "error_code": 0, "result": r })
            }
            (_, "get_device_info") => json!({ "error_code": 0, "result": device_info_result() }),
            (_, "get_emeter_data") => json!({ "error_code": 0, "result": energy_result() }),
            _ => json!({ "error_code": -1002 }),
        };
        let out = cipher.encrypt_at(seq, answer.to_string().as_bytes());
        log.requests.push((seq, body.to_vec(), plain, out.clone()));
        return (200, vec![], out);
    }
    (404, vec![], vec![])
}

/// Request paths with the (random) seq replaced by `{seq}`.
fn normalise(paths: &[String]) -> Vec<String> {
    paths
        .iter()
        .map(|p| match p.split_once("?seq=") {
            Some((head, _)) => format!("{head}?seq={{seq}}"),
            None => p.clone(),
        })
        .collect()
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn creds(password: &str) -> Credentials {
    Credentials { login: LOGIN.to_string(), password: Secret::new(password.to_string()) }
}

fn driver(ip: &str, timeout_ms: u64) -> TapoDriver {
    TapoDriver::new(DriverConfig {
        ip: ip.to_string(),
        credentials: creds(PASSWORD),
        timeout: Duration::from_millis(timeout_ms),
    })
}

fn error_json(e: &DriverError) -> Value {
    let (kind, detail) = match e {
        DriverError::Auth => ("auth", None),
        DriverError::Unreachable(d) => ("unreachable", Some(d.clone())),
        DriverError::Timeout => ("timeout", None),
        DriverError::Protocol(d) => ("protocol", Some(d.clone())),
    };
    json!({ "kind": kind, "detail": detail, "message": e.to_string() })
}

#[tokio::main]
async fn main() {
    let out_path = std::env::args().nth(1).expect("output path");

    // --- Deterministic KLAP vectors from the copied algorithm.
    let auth = auth_hash(LOGIN, PASSWORD);
    let cipher = Cipher::new(&LOCAL_SEED, &REMOTE_SEED, &auth);
    let h1 = handshake1_hash(&LOCAL_SEED, &REMOTE_SEED, &auth);
    let h2 = handshake2_payload(&LOCAL_SEED, &REMOTE_SEED, &auth);
    let seq1 = cipher.seq.wrapping_add(1);
    let seq2 = seq1.wrapping_add(1);
    let info_response = json!({ "error_code": 0, "result": device_info_result() }).to_string();
    let energy_response = json!({ "error_code": 0, "result": energy_result() }).to_string();
    let exchanges = json!([
        {
            "method": "get_device_info",
            "seq": seq1,
            "path": format!("/app/request?seq={seq1}"),
            "request_plain": REQ_DEVICE_INFO,
            "request_body": hex(&cipher.encrypt_at(seq1, REQ_DEVICE_INFO.as_bytes())),
            "response_plain": info_response,
            "response_body": hex(&cipher.encrypt_at(seq1, info_response.as_bytes())),
        },
        {
            "method": "get_energy_meter_data",
            "seq": seq2,
            "path": format!("/app/request?seq={seq2}"),
            "request_plain": REQ_ENERGY,
            "request_body": hex(&cipher.encrypt_at(seq2, REQ_ENERGY.as_bytes())),
            "response_plain": energy_response,
            "response_body": hex(&cipher.encrypt_at(seq2, energy_response.as_bytes())),
        },
    ]);
    // seq is an i32 that wraps, and goes on the wire big-endian in the IV.
    let wrap = json!({
        "from": i32::MAX, "next": i32::MAX.wrapping_add(1),
        "iv_seq_max": hex(&cipher.iv_seq(i32::MAX)), "iv_seq_min": hex(&cipher.iv_seq(i32::MIN)),
        "iv_seq_minus_one": hex(&cipher.iv_seq(-1)),
    });

    // --- Cross-check 1: the real Rust driver against the fake plug, success path.
    let (addr, plug) = start_plug(Mode::Ok, PASSWORD).await;
    let mut d = driver(&addr, 3000);
    let info = d.info().await.expect("info against the fake plug");
    let meter = d.read().await.expect("read against the fake plug");
    let crate_check = {
        let log = plug.log.lock().unwrap();
        let local = log.local_seed.clone().unwrap();
        let c = Cipher::new(&local, &REMOTE_SEED, &auth);
        assert_eq!(log.handshake2.as_deref(), Some(handshake2_payload(&local, &REMOTE_SEED, &auth).as_slice()));
        assert_eq!(log.handshake2_cookie.as_deref(), Some(COOKIE));
        assert_eq!(log.requests.len(), 2);
        assert_eq!(log.requests[0].0, c.seq.wrapping_add(1));
        assert_eq!(log.requests[1].0, c.seq.wrapping_add(2));
        assert_eq!(log.requests[0].2, REQ_DEVICE_INFO);
        assert_eq!(log.requests[1].2, REQ_ENERGY);
        // The crate's own ciphertext, re-made by the copy from the crate's random seed.
        for (seq, body, plain, _) in &log.requests {
            assert_eq!(body, &c.encrypt_at(*seq, plain.as_bytes()), "request bytes");
        }
        // The crate's seed is random, so only what does not depend on it is written out.
        json!({
            "paths": normalise(&log.paths),
            "handshake2_cookie": log.handshake2_cookie,
            "request_plains": log.requests.iter().map(|r| r.2.clone()).collect::<Vec<_>>(),
            "info": { "mac": info.mac.to_string(), "model": info.model, "relay_on": info.relay_on, "on_time_s": info.on_time_s },
            "reading": { "power_w": meter.power_w, "voltage_v": meter.voltage_v, "current_a": meter.current_a },
        })
    };

    // --- Cross-check 2: what the real Rust driver returns for each failure.
    let mut errors = vec![];
    let scenarios: Vec<(&str, Mode, &str, &str)> = vec![
        ("handshake1_403", Mode::Handshake1Forbidden, PASSWORD, "info"),
        ("handshake1_500", Mode::Handshake1Status500, PASSWORD, "info"),
        ("hash_mismatch", Mode::WrongPassword, "another-password", "info"),
        ("no_session_cookie", Mode::NoCookie, PASSWORD, "info"),
        ("handshake2_403", Mode::Handshake2Forbidden, PASSWORD, "info"),
        ("request_403", Mode::RequestForbidden, PASSWORD, "info"),
        ("request_500", Mode::RequestStatus500, PASSWORD, "read"),
        ("device_code_-1501", Mode::DeviceCode(-1501), PASSWORD, "info"),
        ("device_code_1111", Mode::DeviceCode(1111), PASSWORD, "info"),
        ("device_code_1100", Mode::DeviceCode(1100), PASSWORD, "info"),
        ("device_code_1003", Mode::DeviceCode(1003), PASSWORD, "info"),
        ("device_code_-1005", Mode::DeviceCode(-1005), PASSWORD, "info"),
        ("device_code_9999", Mode::DeviceCode(9999), PASSWORD, "read"),
        ("device_code_-1008", Mode::DeviceCode(-1008), PASSWORD, "info"),
        ("device_code_-2101", Mode::DeviceCode(-2101), PASSWORD, "info"),
        ("device_code_-1", Mode::DeviceCode(-1), PASSWORD, "read"),
        ("empty_result", Mode::EmptyResult, PASSWORD, "read"),
        ("bad_mac", Mode::BadMac, PASSWORD, "info"),
        ("silent", Mode::Silent, PASSWORD, "info"),
    ];
    for (name, mode, password, call) in scenarios {
        let (addr, plug) = start_plug(mode, password).await;
        let mut d = driver(&addr, 500);
        let r = if call == "info" { d.info().await.map(|_| ()) } else { d.read().await.map(|_| ()) };
        let e = r.expect_err(name);
        let paths = normalise(&plug.log.lock().unwrap().paths);
        errors.push(json!({
            "scenario": name, "call": call, "plug_password_matches": password == PASSWORD,
            "paths": paths, "error": error_json(&e),
        }));
    }
    // Nothing listens on 127.0.0.1:9 (discard); the connection is refused.
    let e = driver("127.0.0.1:9", 500).info().await.expect_err("refused");
    errors.push(json!({ "scenario": "connection_refused", "call": "info", "address": "127.0.0.1:9", "error": error_json(&e) }));

    // --- Cross-check 3: the real Rust discoverer against a fake plug on 127.0.0.1:20002.
    let (klap_addr, _klap_plug) = start_plug(Mode::Ok, PASSWORD).await;
    let http_port: u16 = klap_addr.rsplit(':').next().unwrap().parse().unwrap();
    let udp = Arc::new(UdpSocket::bind("127.0.0.1:20002").await.expect("bind 127.0.0.1:20002"));
    let reply = discovery_packet(SERIAL, 2, discovery_reply_json("KLAP", http_port, false).to_string().as_bytes());
    let responder = {
        let udp = udp.clone();
        let reply = reply.clone();
        tokio::spawn(async move {
            let mut buf = vec![0u8; 4096];
            let (n, from) = udp.recv_from(&mut buf).await.unwrap();
            udp.send_to(&reply, from).await.unwrap();
            buf[..n].to_vec()
        })
    };
    let found = TapoDiscoverer
        .discover("127.0.0.1", &creds(PASSWORD), Duration::from_secs(2))
        .await
        .expect("discover");
    let crate_probe = responder.await.unwrap();
    // The crate's real probe, re-made by the copy from its own serial and key.
    let crate_serial: [u8; 4] = crate_probe[8..12].try_into().unwrap();
    let crate_json: Value = serde_json::from_slice(&crate_probe[16..]).unwrap();
    let crate_pem = crate_json["params"]["rsa_key"].as_str().unwrap();
    assert_eq!(crate_probe, discovery_probe(crate_serial, crate_pem), "probe bytes");
    assert_eq!(found.len(), 1);

    // The fixed key is in the form the crate's encoder writes.
    {
        use rsa::pkcs1::{DecodeRsaPublicKey, EncodeRsaPublicKey};
        let key = rsa::PublicKey::from_pkcs1_pem(RSA_PEM).unwrap();
        assert_eq!(key.to_pkcs1_pem(rsa::pkcs8::LineEnding::LF).unwrap(), RSA_PEM);
    }
    let probe = discovery_probe(SERIAL, RSA_PEM);
    let klap_reply_json = discovery_reply_json("KLAP", 80, false);
    let tpap_reply_json = discovery_reply_json("TPAP", 80, true);

    let vectors = json!({
        "about": "Generated by crates/wattlark-drivers/examples/klap_vectors from the algorithm of tapo 0.13.0, cross-checked against the crate over loopback. Test credentials only.",
        "credentials": { "login": LOGIN, "password": PASSWORD },
        "klap": {
            "local_seed": hex(&LOCAL_SEED),
            "remote_seed": hex(&REMOTE_SEED),
            "auth_hash": hex(&auth),
            "handshake1_request": hex(&LOCAL_SEED),
            "handshake1_server_hash": hex(&h1),
            "handshake1_response": hex(&[REMOTE_SEED.as_slice(), &h1].concat()),
            "set_cookie": SET_COOKIE,
            "cookie": COOKIE,
            "handshake2_payload": hex(&h2),
            "key": hex(&cipher.key),
            "iv": hex(&cipher.iv),
            "seq": cipher.seq,
            "sig": hex(&cipher.sig),
            "exchanges": exchanges,
            "seq_wrap": wrap,
        },
        "tpap_discover": {
            "request": json!({ "method": "login", "params": { "sub_method": "discover" } }).to_string(),
            "klap_answer": klap_discover_answer(),
            "tpap_answer": tpap_discover_answer(),
        },
        "crate_check": crate_check,
        "errors": errors,
        "discovery": {
            "serial": hex(&SERIAL),
            "rsa_public_pem": RSA_PEM,
            "probe": hex(&probe),
            "probe_json": String::from_utf8(probe[16..].to_vec()).unwrap(),
            "klap_reply": hex(&discovery_packet(SERIAL, 2, klap_reply_json.to_string().as_bytes())),
            "klap_reply_json": klap_reply_json,
            "tpap_reply": hex(&discovery_packet(SERIAL, 2, tpap_reply_json.to_string().as_bytes())),
            "tpap_reply_json": tpap_reply_json,
            "crate_found": found.iter().map(|f| json!({ "mac": f.mac.to_string(), "ip": f.ip, "model": f.model })).collect::<Vec<_>>(),
        },
    });
    std::fs::write(&out_path, serde_json::to_string_pretty(&vectors).unwrap() + "\n").unwrap();
    println!("wrote {out_path}");
}
