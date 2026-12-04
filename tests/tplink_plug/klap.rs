//! The KLAP side of the fake plug (the twin of tests/Unit/Tapo/FakeKlapPlug.php).

use app::support::tplink::klap::KlapCipher;
use sha2::{Digest, Sha256};

use super::http::{Request, Response};
use super::{Inner, LOGIN, answer, hex, klap_vectors, scenario_code};

#[derive(Default)]
pub(crate) struct Session {
    local_seed: Vec<u8>,
}

pub(crate) fn handle(inner: &mut Inner, request: &Request) -> Response {
    let scenario = inner.state.scenario.clone();
    let auth = KlapCipher::auth_hash(LOGIN, &inner.state.password);
    let remote_seed = hex(&klap_vectors()["klap"]["remote_seed"]);

    match request.path.as_str() {
        "/" => Response::json(
            r#"{"error_code":0,"result":{"sub_method":"discover","tpap_preferred":false}}"#,
        ),
        "/app/handshake1" => match scenario.as_str() {
            "handshake1_403" => Response::status(403),
            "handshake1_500" => Response::status(500),
            _ => {
                inner.klap.local_seed = request.body.clone();
                let mut body = remote_seed.clone();
                body.extend(KlapCipher::handshake1_hash(
                    &request.body,
                    &remote_seed,
                    &auth,
                ));
                if scenario == "hash_mismatch" {
                    body[16] ^= 1;
                }
                let mut headers = vec![];
                if scenario != "no_session_cookie" {
                    let cookie = klap_vectors()["klap"]["set_cookie"].as_str().unwrap();
                    headers.push(("set-cookie", cookie.to_string()));
                }
                Response::Answer {
                    status: 200,
                    headers,
                    body,
                }
            }
        },
        "/app/handshake2" => {
            inner.log.handshake2_cookie = request.cookie.clone();
            let expected =
                KlapCipher::handshake2_payload(&inner.klap.local_seed, &remote_seed, &auth);
            match scenario.as_str() {
                "handshake2_403" => Response::status(403),
                _ if request.body != expected => Response::status(400),
                _ => Response::status(200),
            }
        }
        "/app/request" => {
            let seq: i32 = request.query.strip_prefix("seq=").unwrap().parse().unwrap();
            match scenario.as_str() {
                "request_403" => return Response::status(403),
                "request_500" => return Response::status(500),
                _ => {}
            }
            let cipher = KlapCipher::new(&inner.klap.local_seed, &remote_seed, &auth);
            let body = &request.body;
            let signed = Sha256::new()
                .chain_update(cipher.sig())
                .chain_update(seq.to_be_bytes())
                .chain_update(&body[32..])
                .finalize();
            if body[..32] != signed[..] {
                return Response::status(400);
            }
            let plain = String::from_utf8(cipher.decrypt(seq, body).unwrap()).unwrap();
            inner.log.request_bodies.push(body.clone());
            inner.log.request_plains.push(plain.clone());
            let method: serde_json::Value = serde_json::from_str(&plain).unwrap();
            let method = method["method"].as_str().unwrap_or_default();
            let reply = scenario_code(&scenario, "device_code_").unwrap_or_else(|| {
                if scenario == "empty_result" {
                    r#"{"error_code":0}"#.into()
                } else {
                    answer(inner.kind, &inner.state, method)
                }
            });
            Response::ok(cipher.encrypt_at(seq, reply.as_bytes()))
        }
        _ => Response::status(404),
    }
}
