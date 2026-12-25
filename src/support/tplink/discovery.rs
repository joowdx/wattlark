//! The Tapo discovery datagrams on UDP port 20002: a 16-byte header, then JSON.

use serde_json::Value;

use super::crypto::crc32;
use crate::support::Mac;

pub const PORT: u16 = 20002;

/// The probe's public key. Devices answer in plain JSON whatever key they get, so one fixed key
/// stands in for a fresh pair per scan; nothing is ever decrypted with it.
pub const RSA_PUBLIC_PEM: &str = "-----BEGIN RSA PUBLIC KEY-----\n\
MIGJAoGBALx/ozqZ9Gpuznc/GshsYhAk18K6Ysea8FDBEIWt1kvRIrokMccXz6Lp\n\
aBBGsuuyKDZZgt3UJnHUCF04krkjTgbzN8NIydJqVrs/x7LS9ayYbz3xHfJtR1d8\n\
15ZssnnPJdwp8xxqZPUNLKNQURfhP0VnvB9VzdVoFcwAlxW+Tbt/AgMBAAE=\n\
-----END RSA PUBLIC KEY-----\n";

const HEADER: usize = 16;
const CRC_PLACEHOLDER: [u8; 4] = [0x5A, 0x6B, 0x7C, 0x8D];

/// How a device says it wants to be logged in to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthProtocol {
    Klap,
    Tpap,
    Aes,
    AesSsl,
    Unknown,
}

/// A datagram: version 2, `opcode`, flags 17, `serial`, and a CRC-32 over the whole packet
/// computed with a placeholder in its own place.
pub fn packet(serial: u32, opcode: u16, payload: &[u8]) -> Vec<u8> {
    let mut packet = vec![2, 0];
    packet.extend_from_slice(&opcode.to_be_bytes());
    packet.extend_from_slice(&(payload.len() as u16).to_be_bytes());
    packet.extend_from_slice(&[17, 0]);
    packet.extend_from_slice(&serial.to_be_bytes());
    packet.extend_from_slice(&CRC_PLACEHOLDER);
    packet.extend_from_slice(payload);
    let crc = crc32(&packet);
    packet[12..16].copy_from_slice(&crc.to_be_bytes());
    packet
}

pub fn probe(serial: u32) -> Vec<u8> {
    let payload = format!(
        r#"{{"params":{{"rsa_key":{}}}}}"#,
        Value::from(RSA_PUBLIC_PEM)
    );
    packet(serial, 1, payload.as_bytes())
}

/// The JSON after the header, if there is any.
pub fn parse_reply(datagram: &[u8]) -> Option<Value> {
    if datagram.len() <= HEADER {
        return None;
    }
    serde_json::from_str(&String::from_utf8_lossy(&datagram[HEADER..])).ok()
}

pub fn auth_protocol(message: &Value) -> AuthProtocol {
    let result = &message["result"];
    let scheme = &result["mgt_encrypt_schm"];
    let tpap = result["tpap"].is_object();
    if scheme["is_support_https"] == true {
        return if tpap {
            AuthProtocol::Tpap
        } else {
            AuthProtocol::AesSsl
        };
    }
    match scheme["encrypt_type"].as_str() {
        Some("KLAP") => AuthProtocol::Klap,
        Some("AES") => AuthProtocol::Aes,
        Some("TPAP") if tpap => AuthProtocol::Tpap,
        _ => AuthProtocol::Unknown,
    }
}

pub fn http_port(message: &Value) -> Option<u16> {
    message["result"]["mgt_encrypt_schm"]["http_port"]
        .as_u64()
        .and_then(|p| u16::try_from(p).ok())
}

/// The address the device gave for itself.
pub fn ip(message: &Value) -> Option<&str> {
    message["result"]["ip"].as_str()
}

pub fn mac(message: &Value) -> Option<Mac> {
    message["result"]["mac"].as_str()?.parse().ok()
}

/// The device's model without its region: "P110M" of "P110M(EU)".
pub fn model(message: &Value) -> Option<&str> {
    let told = message["result"]["device_model"].as_str()?;
    let model = told.split('(').next()?.trim();
    (!model.is_empty()).then_some(model)
}
