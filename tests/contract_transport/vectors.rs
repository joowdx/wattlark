//! The transports' building blocks against the vectors: ciphers, SPAKE2+ and credentials.

use app::support::tplink::klap::KlapCipher;
use app::support::tplink::spake2p::{self, Keys};
use app::support::tplink::tpap::TpapCipher;
use app::support::tplink::{credential, crypto};
use serde_json::Value;

use super::password;
use super::tplink_meter::{USERNAME, hex, klap_vectors, tpap_vectors};

#[test]
fn klap_cipher_matches_the_vectors() {
    let k = &klap_vectors()["klap"];
    let (local, remote) = (hex(&k["local_seed"]), hex(&k["remote_seed"]));
    let auth = KlapCipher::auth_hash(USERNAME, password());
    assert_eq!(auth.to_vec(), hex(&k["auth_hash"]));
    assert_eq!(
        KlapCipher::handshake1_hash(&local, &remote, &auth).to_vec(),
        hex(&k["handshake1_server_hash"])
    );
    assert_eq!(
        KlapCipher::handshake2_payload(&local, &remote, &auth).to_vec(),
        hex(&k["handshake2_payload"])
    );
    let cipher = KlapCipher::new(&local, &remote, &auth);
    assert_eq!(cipher.key().to_vec(), hex(&k["key"]));
    assert_eq!(cipher.iv_for(cipher.seq())[..12], hex(&k["iv"])[..]);
    assert_eq!(cipher.seq(), k["seq"].as_i64().unwrap() as i32);
    assert_eq!(cipher.sig().to_vec(), hex(&k["sig"]));
    let wrap = &k["seq_wrap"];
    let from = wrap["from"].as_i64().unwrap() as i32;
    assert_eq!(from.wrapping_add(1), wrap["next"].as_i64().unwrap() as i32);
    assert_eq!(cipher.iv_for(from).to_vec(), hex(&wrap["iv_seq_max"]));
    assert_eq!(
        cipher.iv_for(from.wrapping_add(1)).to_vec(),
        hex(&wrap["iv_seq_min"])
    );
    assert_eq!(cipher.iv_for(-1).to_vec(), hex(&wrap["iv_seq_minus_one"]));
    for e in k["exchanges"].as_array().unwrap() {
        let seq: i32 = e["path"]
            .as_str()
            .unwrap()
            .rsplit('=')
            .next()
            .unwrap()
            .parse()
            .unwrap();
        assert_eq!(
            cipher.encrypt_at(seq, e["request_plain"].as_str().unwrap().as_bytes()),
            hex(&e["request_body"])
        );
        let plain = cipher.decrypt(seq, &hex(&e["response_body"])).unwrap();
        assert_eq!(plain, e["response_plain"].as_str().unwrap().as_bytes());
    }
}

#[test]
fn tpap_ccm_matches_the_vectors() {
    let c = &tpap_vectors()["ccm"];
    let known = &c["known_answer"];
    let seq = known["seq"].as_i64().unwrap() as i32;
    let cipher = TpapCipher::new(&hex(&c["shared_key"]), seq);
    assert_eq!(cipher.key().to_vec(), hex(&c["key"]));
    assert_eq!(cipher.base_nonce().to_vec(), hex(&c["base_nonce"]));
    let plain = known["plain"].as_str().unwrap().as_bytes();
    assert_eq!(cipher.encrypt_at(seq, plain), hex(&known["body"]));
    assert_eq!(cipher.decrypt(seq, &hex(&known["body"])).unwrap(), plain);
    assert!(
        cipher
            .decrypt(seq.wrapping_add(1), &hex(&known["body"]))
            .is_err()
    );
    let wrap = &c["wrap"];
    let from = wrap["from"].as_i64().unwrap() as i32;
    let next = wrap["next"].as_i64().unwrap() as i32;
    assert_eq!(cipher.nonce(from).to_vec(), hex(&wrap["nonce_max"]));
    assert_eq!(cipher.nonce(next).to_vec(), hex(&wrap["nonce_min"]));
    assert_eq!(cipher.nonce(-1).to_vec(), hex(&wrap["nonce_minus_one"]));
    let request = br#"{"method":"get_emeter_data","params":null}"#;
    let mut wrapping = TpapCipher::new(&hex(&c["shared_key"]), from);
    assert_eq!(wrapping.encrypt(request), hex(&wrap["body_max"]));
    assert_eq!(wrapping.seq(), next);
    assert_eq!(wrapping.encrypt(request), hex(&wrap["body_min"]));
}

#[test]
fn spake2p_matches_rfc_9383() {
    let r = &tpap_vectors()["spake2p"]["rfc9383"];
    let (w0, w1, x) = (
        spake2p::reduce(&hex(&r["w0"])),
        spake2p::reduce(&hex(&r["w1"])),
        spake2p::reduce(&hex(&r["x"])),
    );
    let proof = spake2p::prove(
        &hex(&r["context"]),
        &hex(&r["prover_identity"]),
        &hex(&r["verifier_identity"]),
        &x,
        &w0,
        &w1,
        &hex(&r["verifier_share"]),
    )
    .unwrap();
    assert_eq!(proof.share, hex(&r["share"]));
    assert_eq!(proof.z, hex(&r["z"]));
    assert_eq!(proof.v, hex(&r["v"]));
    check_keys(&proof.keys, r);
    assert_eq!(proof.confirm.to_vec(), hex(&r["confirm"]));
    assert_eq!(proof.expected_confirm.to_vec(), hex(&r["verifier_confirm"]));
}

fn check_keys(keys: &Keys, v: &Value) {
    assert_eq!(keys.main_key.to_vec(), hex(&v["main_key"]));
    assert_eq!(
        keys.prover_confirm_key.to_vec(),
        hex(&v["prover_confirm_key"])
    );
    assert_eq!(
        keys.verifier_confirm_key.to_vec(),
        hex(&v["verifier_confirm_key"])
    );
    assert_eq!(keys.shared_key.to_vec(), hex(&v["shared_key"]));
}

#[test]
fn spake2p_scalars_and_credentials_match_the_vectors() {
    let s = &tpap_vectors()["spake2p"];
    assert_eq!(spake2p::encode(&spake2p::m())[1..33], hex(&s["m"])[1..]);
    assert_eq!(spake2p::encode(&spake2p::n())[1..33], hex(&s["n"])[1..]);
    for r in s["scalar_reductions"].as_array().unwrap() {
        assert_eq!(
            spake2p::scalar_bytes(&spake2p::reduce(&hex(&r["wide"]))).to_vec(),
            hex(&r["scalar"])
        );
    }
    let w = &s["w0_w1"];
    let (w0, w1) = spake2p::w0_w1(
        w["credential"].as_str().unwrap().as_bytes(),
        &hex(&w["salt"]),
        w["iterations"].as_u64().unwrap() as u32,
    );
    assert_eq!(spake2p::scalar_bytes(&w0).to_vec(), hex(&w["w0"]));
    assert_eq!(spake2p::scalar_bytes(&w1).to_vec(), hex(&w["w1"]));
    for c in s["credentials"].as_array().unwrap() {
        let got = credential::credential(c["password"].as_str().unwrap(), Some(&c["extra_crypt"]))
            .unwrap();
        assert_eq!(
            got,
            c["credential"].as_str().unwrap(),
            "{}",
            c["extra_crypt"]
        );
    }
}

#[test]
fn the_tpap_handshake_values_match_the_vectors() {
    let h = &tpap_vectors()["handshake"];
    let credential = credential::credential(password(), Some(&h["extra_crypt"])).unwrap();
    assert_eq!(credential, h["credential"].as_str().unwrap());
    let (salt, iterations) = (hex(&h["salt"]), h["iterations"].as_u64().unwrap() as u32);
    assert_eq!(
        crypto::pbkdf2_sha256(credential.as_bytes(), &salt, iterations, 80),
        hex(&h["pbkdf2"])
    );
    let (w0, w1) = spake2p::w0_w1(credential.as_bytes(), &salt, iterations);
    assert_eq!(spake2p::scalar_bytes(&w0).to_vec(), hex(&h["w0"]));
    assert_eq!(spake2p::scalar_bytes(&w1).to_vec(), hex(&h["w1"]));
    let context = spake2p::context(&hex(&h["user_random"]), &hex(&h["dev_random"]));
    assert_eq!(context.to_vec(), hex(&h["context"]));
    let x = spake2p::reduce(&[vec![0; 16], hex(&h["x"])].concat());
    let proof = spake2p::prove(&context, b"", b"", &x, &w0, &w1, &hex(&h["dev_share"])).unwrap();
    assert_eq!(proof.share, hex(&h["share"]));
    assert_eq!(proof.z, hex(&h["z"]));
    assert_eq!(proof.v, hex(&h["v"]));
    check_keys(&proof.keys, h);
    assert_eq!(proof.confirm.to_vec(), hex(&h["user_confirm"]));
    assert_eq!(proof.expected_confirm.to_vec(), hex(&h["dev_confirm"]));
    let cipher = TpapCipher::new(
        &proof.keys.shared_key,
        h["start_seq"].as_i64().unwrap() as i32,
    );
    assert_eq!(cipher.key().to_vec(), hex(&h["key"]));
    assert_eq!(cipher.base_nonce().to_vec(), hex(&h["base_nonce"]));
    for e in h["exchanges"].as_array().unwrap() {
        let seq = e["seq"].as_i64().unwrap() as i32;
        assert_eq!(
            cipher.encrypt_at(seq, e["request_plain"].as_str().unwrap().as_bytes()),
            hex(&e["request_body"])
        );
        assert_eq!(
            cipher.decrypt(seq, &hex(&e["response_body"])).unwrap(),
            e["response_plain"].as_str().unwrap().as_bytes()
        );
    }
}
