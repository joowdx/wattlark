//! Test-only vector generator for the Laravel rewrite (spec 006, T009, research R16). Writes
//! `audit_vectors.json` and `crypto_vectors.json` into the directory given as the first argument.
//! It changes no server behaviour.

use serde_json::{Value, json};
use wattlark_core::audit::{AuditEntry, ChainedEntry, canonical_json, chain};
use wattlark_core::{AccountId, Secret};
use wattlark_server::secrets::MasterKey;

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn entry(seq: i64, actor: Option<i64>, shop: Option<i64>, entity: &str, action: &str, data: Value) -> AuditEntry {
    AuditEntry {
        seq,
        ts_ms: 1_764_806_400_000 + seq * 1_000,
        actor_user_id: actor,
        shop_id: shop,
        entity: entity.into(),
        entity_id: seq * 10,
        action: action.into(),
        data,
    }
}

#[tokio::main]
async fn main() {
    let dir = std::env::args().nth(1).expect("usage: vectors <out dir>");

    // Canonical JSON cases: control characters, non-ASCII, slashes, nesting, key order.
    let canon_inputs = vec![
        json!({"b": 1, "a": 2}),
        json!({"s": "tab\there\nnew\rret\u{8}bs\u{c}ff\u{1}\u{1f}\u{7f}"}),
        json!({"s": "quote\" back\\ slash/ ünïcödé 日本 🙂"}),
        json!({"z": [3, {"y": null, "x": true}], "a": {"d": false, "c": -42}}),
        json!({"Z": 1, "a": 2, "_": 3, "é": 4, "e": 5}),
        json!([]),
        json!({}),
        json!("plain string"),
        json!(9_007_199_254_740_993_i64),
    ];
    let canonical: Vec<Value> = canon_inputs
        .iter()
        .map(|v| json!({"input": v, "canonical": canonical_json(v)}))
        .collect();

    // A chain with tricky data.
    let entries = vec![
        entry(1, None, None, "user", "create", json!({"login": "owner", "role": "owner", "password": "<set>"})),
        entry(2, Some(1), None, "shop", "create", json!({"name": "Ünïcode Laundry 🧺", "time_zone": "Asia/Manila"})),
        entry(3, Some(1), Some(1), "machine", "create", json!({"name": "Washer\t#1\n\"big\"", "kind": "washer"})),
        entry(4, Some(1), Some(1), "shop", "update", json!({})),
        entry(5, None, Some(1), "device", "address_change", json!({"old": "192.168.1.50", "new": "192.168.1.51"})),
        entry(6, Some(1), Some(1), "machine", "update", json!({"name": "ctl\u{1}\u{1f}/slash", "active": false})),
    ];
    let mut chained: Vec<ChainedEntry> = Vec::new();
    for e in entries {
        let c = chain(chained.last(), e);
        chained.push(c);
    }
    let chain_rows: Vec<Value> = chained
        .iter()
        .map(|c| {
            json!({
                "seq": c.entry.seq,
                "ts_ms": c.entry.ts_ms,
                "actor_user_id": c.entry.actor_user_id,
                "shop_id": c.entry.shop_id,
                "entity": c.entry.entity,
                "entity_id": c.entry.entity_id,
                "action": c.entry.action,
                "data": canonical_json(&c.entry.data),
                "prev_hash": hex(&c.prev_hash),
                "hash": hex(&c.hash),
            })
        })
        .collect();
    let audit = json!({"canonical": canonical, "chain": chain_rows});
    std::fs::write(format!("{dir}/audit_vectors.json"), serde_json::to_string_pretty(&audit).unwrap()).unwrap();

    // Sealed vendor passwords under a known key.
    let key_bytes: [u8; 32] = core::array::from_fn(|i| i as u8);
    let key = MasterKey::from_bytes(key_bytes);
    let mut sealed = Vec::new();
    for (account, pw) in [(1_i64, "plug-Secret-7f3a9c"), (42, "ünïcödé pässwörd 🙂"), (9_007_199_254_740_993, "x")] {
        let s = key.encrypt(AccountId(account), &Secret::new(pw.into()));
        sealed.push(json!({"account_id": account, "password": pw, "nonce": hex(&s.nonce), "ciphertext": hex(&s.ciphertext)}));
    }

    // Owner password hashes (argon2id PHC strings from the server's own hasher).
    let mut hashes = Vec::new();
    for pw in ["test-owner-password-1", "ünïcödé pässwörd 🙂"] {
        let phc = wattlark_server::auth::hash_password(&Secret::new(pw.into())).await;
        hashes.push(json!({"password": pw, "phc": phc}));
    }

    let crypto = json!({"master_key": hex(&key_bytes), "sealed": sealed, "argon2id": hashes});
    std::fs::write(format!("{dir}/crypto_vectors.json"), serde_json::to_string_pretty(&crypto).unwrap()).unwrap();
}
