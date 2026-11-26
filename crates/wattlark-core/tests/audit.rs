use serde_json::json;
use wattlark_core::audit::{
    AuditEntry, ChainedEntry, GENESIS, Verify, canonical_json, chain, verify_chain,
};

fn entry(seq: i64, data: serde_json::Value) -> AuditEntry {
    AuditEntry {
        seq,
        ts_ms: 1_700_000_000_000 + seq,
        actor_user_id: Some(1),
        shop_id: Some(7),
        entity: "machine".into(),
        entity_id: seq,
        action: "create".into(),
        data,
    }
}

fn build(n: i64) -> Vec<ChainedEntry> {
    let mut out: Vec<ChainedEntry> = Vec::new();
    for seq in 1..=n {
        let c = chain(
            out.last(),
            entry(seq, json!({"name": format!("Washer {seq}")})),
        );
        out.push(c);
    }
    out
}

#[test]
fn genesis_prev_hash_is_zeros() {
    let c = build(1);
    assert_eq!(c[0].prev_hash, GENESIS);
    assert_eq!(c[0].prev_hash, [0u8; 32]);
}

#[test]
fn appended_chain_verifies() {
    let c = build(5);
    assert_eq!(c[1].prev_hash, c[0].hash);
    assert_eq!(verify_chain(&c), Verify::Ok { entries: 5 });
    assert_eq!(verify_chain(&[]), Verify::Ok { entries: 0 });
}

#[test]
fn changed_data_is_detected() {
    let mut c = build(4);
    c[2].entry.data = json!({"name": "Dryer"});
    assert_eq!(verify_chain(&c), Verify::Broken { first_bad_seq: 3 });
}

#[test]
fn changed_prev_hash_is_detected() {
    let mut c = build(4);
    c[1].prev_hash = [9; 32];
    assert_eq!(verify_chain(&c), Verify::Broken { first_bad_seq: 2 });
}

#[test]
fn removed_entry_is_detected() {
    let mut c = build(4);
    c.remove(1);
    assert_eq!(verify_chain(&c), Verify::Broken { first_bad_seq: 2 });
}

#[test]
fn removed_last_entry_keeps_a_valid_prefix() {
    // Truncation is caught by comparing the count with the stored max seq (store level);
    // the chain itself stays valid.
    let mut c = build(3);
    c.pop();
    assert_eq!(verify_chain(&c), Verify::Ok { entries: 2 });
}

#[test]
fn canonical_json_sorts_keys_without_whitespace() {
    let v = json!({"b": 1, "a": {"d": [1, 2], "c": null}, "é": "x"});
    assert_eq!(
        canonical_json(&v),
        r#"{"a":{"c":null,"d":[1,2]},"b":1,"é":"x"}"#
    );
}

#[test]
fn hash_depends_on_every_field() {
    let base = entry(1, json!({}));
    let h = chain(None, base.clone()).hash;
    let mut variants = vec![];
    let mut e = base.clone();
    e.ts_ms += 1;
    variants.push(e);
    let mut e = base.clone();
    e.actor_user_id = None;
    variants.push(e);
    let mut e = base.clone();
    e.shop_id = None;
    variants.push(e);
    let mut e = base.clone();
    e.entity = "shop".into();
    variants.push(e);
    let mut e = base.clone();
    e.entity_id = 2;
    variants.push(e);
    let mut e = base.clone();
    e.action = "update".into();
    variants.push(e);
    for v in variants {
        assert_ne!(chain(None, v).hash, h);
    }
}
