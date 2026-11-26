use wattlark_core::Mac;

#[test]
fn normalises_colon_dash_and_bare_forms() {
    for s in [
        "aa:bb:cc:dd:ee:0f",
        "AA-BB-CC-DD-EE-0F",
        "aabbccddee0f",
        " Aa:bB:cc:DD:ee:0F ",
    ] {
        let m: Mac = s.parse().unwrap();
        assert_eq!(m.to_string(), "AA:BB:CC:DD:EE:0F", "input {s:?}");
    }
}

#[test]
fn equal_after_normalising() {
    let a: Mac = "aa-bb-cc-dd-ee-ff".parse().unwrap();
    let b: Mac = "AA:BB:CC:DD:EE:FF".parse().unwrap();
    assert_eq!(a, b);
}

#[test]
fn rejects_invalid_input() {
    for s in [
        "",
        "aa:bb:cc:dd:ee",
        "aa:bb:cc:dd:ee:ff:00",
        "gg:bb:cc:dd:ee:ff",
        "aa:bb-cc:dd:ee:ff",
        "aa.bb.cc.dd.ee.ff",
        "aabbccddeef",
        "+a:bb:cc:dd:ee:ff",
    ] {
        assert!(s.parse::<Mac>().is_err(), "accepted {s:?}");
    }
}

#[test]
fn serde_round_trip_uses_normal_form() {
    let m: Mac = serde_json::from_str("\"aa-bb-cc-dd-ee-ff\"").unwrap();
    assert_eq!(serde_json::to_string(&m).unwrap(), "\"AA:BB:CC:DD:EE:FF\"");
    assert!(serde_json::from_str::<Mac>("\"nope\"").is_err());
}
