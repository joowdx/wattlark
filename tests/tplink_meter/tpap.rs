//! The TPAP side of the fake meter: the verifier
//! side of SPAKE2+ with the vectors' `y`, so an "ok" login replays the vectors byte for byte.

use app::support::tplink::sorted_json;
use app::support::tplink::spake2p::{self, Keys};
use app::support::tplink::tpap::TpapCipher;
use app::support::tplink::{credential, crypto};
use p256::{ProjectivePoint, Scalar};
use serde_json::{Value, json};

use super::http::{Request, Response};
use super::{Inner, answer, hex, scenario_code, tpap_vectors};

pub const STOK: &str = "0123456789abcdef0123456789abcdef";
pub const START_SEQ: i32 = 1234;
pub const ITERATIONS: u32 = 10000;

#[derive(Default)]
pub(crate) struct Session {
    verifier: Option<Verifier>,
    cipher: Option<TpapCipher>,
}

struct Verifier {
    w0: Scalar,
    w1: Scalar,
    y: Scalar,
    context: [u8; 32],
    dev_share: Vec<u8>,
}

pub(crate) fn handle(inner: &mut Inner, request: &Request) -> Response {
    match request.path.as_str() {
        "/" => login(inner, &request.body),
        p if p == format!("/stok={STOK}/ds") => ds(inner, &request.body),
        _ => Response::status(404),
    }
}

fn login(inner: &mut Inner, body: &[u8]) -> Response {
    let login: Value = serde_json::from_slice(body).unwrap_or_default();
    let params = &login["params"];
    let sub_method = params["sub_method"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    let mut redacted = login.clone();
    for key in ["user_random", "user_share", "user_confirm"] {
        if redacted["params"].get(key).is_some() {
            redacted["params"][key] = format!("{{{key}}}").into();
        }
    }
    inner.log.sub_methods.push(sub_method.clone());
    inner.log.login_bodies.push(sorted_json(&redacted));
    inner
        .log
        .raw_login_bodies
        .push(String::from_utf8_lossy(body).into());

    let scenario = inner.state.scenario.clone();
    match sub_method.as_str() {
        // A P110 in TPAP mode answers the HTTP discover with a web page.
        "discover" if scenario == "discover_html" => {
            Response::ok("<html><body><center>200 OK</center></body></html>")
        }
        "discover" => match scenario_code(&scenario, "discover_code_") {
            Some(code) => Response::json(code),
            None => Response::json(json!({"error_code": 0, "result": discover(inner)}).to_string()),
        },
        "pake_register" => register(inner, params),
        "pake_share" => share(inner, params),
        _ => Response::json(r#"{"error_code":-40210}"#),
    }
}

fn discover(inner: &Inner) -> Value {
    let port = inner.port;
    let tpap = match inner.state.scenario.as_str() {
        "discover_pake_0" => json!({"tls": 0, "dac": 0, "noc": 0, "pake": [0], "port": port}),
        "discover_tls_2" => json!({"tls": 2, "dac": 0, "noc": 0, "pake": [2], "port": port}),
        "discover_unreadable_tpap" => json!({"tls": 0, "pake": [2]}),
        _ => {
            let tls = i32::from(inner.state.tls);
            json!({"tls": tls, "dac": 1, "noc": 1, "pake": [2], "port": port})
        }
    };
    json!({"sub_method": "discover", "tpap_preferred": true, "mac": "AABBCCDDEE01", "tpap": tpap})
}

/// The extra_crypt that pake_register answers with, by scenario.
fn extra_crypt(scenario: &str) -> Option<Value> {
    let by_scenario = |name: &str| {
        tpap_vectors()["crate_check"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["scenario"] == name)
            .map(|c| c["extra_crypt"].clone())
    };
    match scenario {
        "no_extra_crypt" => None,
        "extra_crypt_passwd_id_3" => {
            Some(json!({"type": "password_shadow", "params": {"passwd_id": 3}}))
        }
        _ => by_scenario(scenario).or_else(|| by_scenario("passwd_id_2")),
    }
}

fn register(inner: &mut Inner, params: &Value) -> Response {
    let scenario = inner.state.scenario.clone();
    if let Some(code) = scenario_code(&scenario, "register_code_") {
        return Response::json(code);
    }
    match scenario.as_str() {
        "register_500" => return Response::status(500),
        "register_not_json" => return Response::ok("not json"),
        "register_no_result" => return Response::json(r#"{"error_code":0}"#),
        _ => {}
    }
    let user_random = crypto::base64_decode(params["user_random"].as_str().unwrap()).unwrap();
    let dev_random: Vec<u8> = (0x40..=0x5f).collect();
    let salt = hex(&tpap_vectors()["handshake"]["salt"]);
    let extra = extra_crypt(&scenario);
    // The device holds the transformed password; an unsupported transform still gets an answer.
    let password = &inner.state.password;
    let credential =
        credential::credential(password, extra.as_ref()).unwrap_or_else(|_| password.clone());
    let (w0, w1) = spake2p::w0_w1(credential.as_bytes(), &salt, ITERATIONS);
    let y = spake2p::reduce(&hex(&tpap_vectors()["handshake"]["y"]));
    let mut dev_share = spake2p::encode(&(ProjectivePoint::GENERATOR * y + spake2p::n() * w0));
    if scenario == "bad_dev_share" {
        dev_share = [vec![4], vec![1; 64]].concat();
    }
    let context = spake2p::context(&user_random, &dev_random);
    let mut result = json!({
        "dev_random": crypto::base64_encode(&dev_random),
        "dev_salt": crypto::base64_encode(&salt),
        "dev_share": crypto::base64_encode(&dev_share),
        "cipher_suites": if scenario == "cipher_suite_2" { 2 } else { 1 },
        "iterations": if scenario == "iterations_0" { 0 } else { ITERATIONS },
        "encryption": "aes_128_ccm",
    });
    if let Some(extra) = extra {
        result["extra_crypt"] = extra;
    }
    inner.tpap.verifier = Some(Verifier {
        w0,
        w1,
        y,
        context,
        dev_share,
    });
    Response::json(json!({"error_code": 0, "result": result}).to_string())
}

fn share(inner: &mut Inner, params: &Value) -> Response {
    let scenario = inner.state.scenario.clone();
    if let Some(code) = scenario_code(&scenario, "share_code_") {
        return Response::json(code);
    }
    let refuse = || Response::json(r#"{"error_code":-2203}"#);
    let decode = |key: &str| crypto::base64_decode(params[key].as_str().unwrap_or_default());
    let (Some(v), Some(share), Some(user_confirm)) = (
        &inner.tpap.verifier,
        decode("user_share"),
        decode("user_confirm"),
    ) else {
        return refuse();
    };
    let Some(x) = spake2p::decode(&share) else {
        return refuse();
    };
    let (m, n) = (spake2p::m(), spake2p::n());
    let z = (x - m * v.w0) * v.y;
    let big_v = ProjectivePoint::GENERATOR * (v.w1 * v.y);
    let keys = Keys::from_transcript(&spake2p::transcript(&[
        &v.context,
        b"",
        b"",
        &spake2p::encode(&m),
        &spake2p::encode(&n),
        &share,
        &v.dev_share,
        &spake2p::encode(&z),
        &spake2p::encode(&big_v),
        &spake2p::scalar_bytes(&v.w0),
    ]));
    // A wrong password shows as a user_confirm the device cannot check.
    if crypto::hmac_sha256(&keys.prover_confirm_key, &v.dev_share)[..] != user_confirm[..] {
        return refuse();
    }
    let mut dev_confirm = crypto::hmac_sha256(&keys.verifier_confirm_key, &share);
    if scenario == "bad_dev_confirm" {
        dev_confirm[0] ^= 1;
    }
    inner.tpap.cipher = Some(TpapCipher::new(&keys.shared_key, START_SEQ));
    let result = json!({
        "dev_confirm": crypto::base64_encode(&dev_confirm),
        "stok": STOK,
        "start_seq": START_SEQ,
    });
    Response::json(json!({"error_code": 0, "result": result}).to_string())
}

fn ds(inner: &mut Inner, body: &[u8]) -> Response {
    let scenario = inner.state.scenario.clone();
    if let Some(code) = scenario_code(&scenario, "request_plain_code_") {
        return Response::json(code);
    }
    match scenario.as_str() {
        "request_403" => return Response::status(403),
        "request_500" => return Response::status(500),
        _ => {}
    }
    let Some(cipher) = &inner.tpap.cipher else {
        return Response::status(400);
    };
    if body.len() < 20 {
        return Response::status(400);
    }
    let seq = i32::from_be_bytes(body[..4].try_into().unwrap());
    let plain = String::from_utf8(cipher.decrypt(seq, body).unwrap()).unwrap();
    let method: Value = serde_json::from_str(&plain).unwrap();
    let method = method["method"].as_str().unwrap_or_default().to_string();
    let reply = scenario_code(&scenario, "device_code_").unwrap_or_else(|| {
        if scenario == "empty_result" {
            r#"{"error_code":0}"#.into()
        } else {
            answer(inner.kind, &inner.state, &method)
        }
    });
    let encrypted = cipher.encrypt_at(seq, reply.as_bytes());
    inner.log.request_plains.push(plain);
    inner.log.request_seqs.push(seq);
    inner.log.request_bodies.push(body.to_vec());
    Response::ok(encrypted)
}
