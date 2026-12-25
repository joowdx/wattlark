//! How TP-Link failures become [`DriverError`]s, with the texts of the tapo crate 0.13.0 that
//! the meter vectors were recorded from.

use serde_json::Value;

use crate::services::DriverError;

/// Device codes that mean the login or the session is no good.
const AUTH_CODES: [i64; 9] = [-1501, 1111, 1100, 1003, -1005, -2101, -2203, 9999, -40401];

pub fn device_error(code: i64) -> DriverError {
    if AUTH_CODES.contains(&code) {
        return DriverError::Auth;
    }
    DriverError::Protocol(format!("Device error {code}: {}", error_kind(code)))
}

pub fn http_error(status: u16, description: &str) -> DriverError {
    DriverError::Protocol(format!("HTTP error {status}: {description}"))
}

pub fn response_error(description: &str) -> DriverError {
    DriverError::Protocol(format!("Response error: {description}"))
}

pub fn empty_result() -> DriverError {
    DriverError::Protocol("Unexpected empty result".into())
}

pub fn unsupported_tpap(detail: &str) -> DriverError {
    DriverError::Protocol(format!(
        "Unsupported protocol: TPAP: The device uses a variant of the TPAP protocol that is not \
         supported yet ({detail}). On some devices, turning on Third-Party Compatibility in the \
         Tapo app (Me > Third-Party Services) switches the device to a protocol that is \
         supported. If that does not help, please open an issue with this message and the \
         device model."
    ))
}

/// The `result` of a device answer `{"error_code": 0, "result": {...}}`.
pub fn result(plain: &[u8]) -> Result<Value, DriverError> {
    let serde = |m: &str| DriverError::Protocol(m.to_string());
    let answer: Value = serde_json::from_slice(plain).map_err(|e| serde(&e.to_string()))?;
    if !answer.is_object() {
        return Err(serde("invalid type: expected struct TapoResponse"));
    }
    let Some(code) = answer["error_code"].as_i64() else {
        return Err(serde("missing field `error_code`"));
    };
    if code != 0 {
        return Err(device_error(code));
    }
    match &answer["result"] {
        Value::Null => Err(empty_result()),
        Value::Object(_) => Ok(answer["result"].clone()),
        Value::Array(a) if a.is_empty() => Ok(answer["result"].clone()),
        _ => Err(serde("invalid type: expected a result object")),
    }
}

/// `value` as JSON with every object's keys sorted, as serde writes the device's structs.
pub fn sorted_json(value: &Value) -> String {
    match value {
        Value::Object(map) => {
            let mut keys: Vec<_> = map.keys().collect();
            keys.sort();
            let fields: Vec<String> = keys
                .into_iter()
                .map(|k| format!("{}:{}", Value::from(k.as_str()), sorted_json(&map[k])))
                .collect();
            format!("{{{}}}", fields.join(","))
        }
        Value::Array(items) => {
            let items: Vec<String> = items.iter().map(sorted_json).collect();
            format!("[{}]", items.join(","))
        }
        other => other.to_string(),
    }
}

/// error_kind() of tapo 0.13.0 responses/tapo_response.rs; any other code is UNKNOWN.
fn error_kind(code: i64) -> &'static str {
    match code {
        -1002 => "UNKNOWN_METHOD",
        -1003 => "JSON_DECODE_FAIL",
        -1004 => "JSON_ENCODE_FAIL",
        -1008 => "PARAMS",
        -1010 => "PUBLIC_KEY",
        -1501 => "LOGIN",
        9999 => "SESSION_TIMEOUT",
        -1802 => "SCHEDULE_FULL",
        -1803 => "SCHEDULE_CONFLICT",
        -1805 => "SCHEDULE_INDEX",
        -2101 => "TPAP_AUTH_ATTEMPTS_LIMIT",
        -2201 => "TPAP_CIPHER_SUITES_UNSUPPORTED",
        -2202 => "TPAP_PASSCODE_TYPE_UNSUPPORTED",
        -2203 => "TPAP_CREDENTIALS",
        -2402 => "TPAP_SESSION_INVALID",
        -40106 => "UNSUPPORTED_METHOD",
        -40109 => "ONE_SECOND_REPEAT_REQUEST",
        -40203 => "BIND_SENSOR_EXISTS",
        -40210 | 40210 => "PROTOCOL_FORMAT_ERROR",
        -40211 => "MISSING_NECESSARY_PARAMS",
        -40321 => "IP_CONFLICT",
        -40401 => "SESSION_EXPIRED",
        -40404 => "DEVICE_BLOCKED",
        -40405 => "DEVICE_FACTORY",
        -40406 => "OUT_OF_LIMIT",
        -40407 => "OTHER_ERROR",
        -40408 => "SYSTEM_BLOCKED",
        -40409 => "NONCE_EXPIRED",
        -40412 => "HOMEKIT_LOGIN_FAIL",
        -40413 => "INVALID_NONCE",
        -40414 => "NEED_LOGIN_BY_LOCAL_PASSWORD",
        -60506 => "LOCAL_ACCOUNT_OLD_PWD_ERROR",
        -69051 => "DIAGNOSE_TYPE_NOT_SUPPORT",
        -69052 => "DIAGNOSE_TASK_FULL",
        -69053 => "DIAGNOSE_TASK_BUSY",
        -69055 => "DIAGNOSE_INTERNAL_ERROR",
        -69056 => "DIAGNOSE_ID_NOT_FOUND",
        -69057 => "DIAGNOSE_TASK_NULL",
        -69060 => "CLOUD_LINK_DOWN",
        -69061 => "ONVIF_SET_WRONG_TIME",
        -69062 => "CLOUD_NTP_NO_RESPONSE",
        -69063 => "CLOUD_GET_WRONG_TIME",
        -69064 => "SNTP_SRV_NO_RESPONSE",
        -69065 => "SNTP_GET_WRONG_TIME",
        -69076 => "LINK_UNCONNECTED",
        -69077 => "WIFI_SIGNAL_WEAK",
        -69078 => "LOCAL_NETWORK_POOR",
        -69079 => "CLOUD_NETWORK_POOR",
        -69080 => "INTER_NETWORK_POOR",
        -69081 => "DNS_TIMEOUT",
        -69082 => "DNS_ERROR",
        -69083 => "PING_NO_RESPONSE",
        -69084 => "DHCP_MULTI_SERVER",
        -69085 => "DHCP_ERROR",
        -69094 => "STREAM_SESSION_CLOSE",
        -69095 => "STREAM_BITRATE_EXCEPTION",
        -69096 => "STREAM_FULL",
        -69097 => "STREAM_NO_INTERNET",
        -71105 => "PLAYBACK_SEARCH_FAILED",
        -71114 => "STORAGE_NOT_EXIST",
        -71115 => "STORAGE_SD_LOADING",
        -72101 => "HARDWIRED_NOT_FOUND",
        -80101 => "ENCRYPT_NOT_SUPPORT",
        -90000 => "FFS_NONE_PWD",
        -90001 => "TSS_NONE_PWD",
        40108 => "TIMEOUT_ERROR",
        _ => "UNKNOWN",
    }
}
