//! Spec 015: the text of a payment code (research R2 and R8), over the made-up examples that the
//! app's tests read too.

use crate::f015_common;

use app::support::Money;
use app::support::payment_qr::{CodeRefusal, PaymentCode, banks};
use f015_common::examples;
use serde_json::{Value, json};

fn reason(refusal: CodeRefusal) -> Value {
    serde_json::to_value(refusal).unwrap()
}

/// The reason for refusing every example with it.
fn refused(expected: &str) {
    let of_reason: Vec<_> = examples()
        .refused
        .into_iter()
        .filter(|r| r.reason == expected)
        .collect();
    assert!(!of_reason.is_empty(), "no example of {expected}");
    for example in of_reason {
        let refusal = PaymentCode::read(&example.content).expect_err(&example.what);
        assert_eq!(reason(refusal), json!(expected), "{}", example.what);
    }
}

/// The numbered fields of a text, by the format's own rule: two digits, a length, a value.
fn fields(text: &str) -> Vec<(String, String)> {
    let mut chars = text.chars();
    let mut out = Vec::new();
    loop {
        let id: String = chars.by_ref().take(2).collect();
        if id.is_empty() {
            return out;
        }
        let length: String = chars.by_ref().take(2).collect();
        let value = chars.by_ref().take(length.parse().unwrap()).collect();
        out.push((id, value));
    }
}

#[test]
fn a_code_tells_its_bank_account_and_name() {
    for example in examples().codes {
        let code = PaymentCode::read(&example.content).expect(&example.what);
        assert_eq!(code.content(), example.content);
        assert_eq!(json!(code.kind()), json!(example.kind), "{}", example.what);
        assert_eq!(code.bank_id(), example.bank_id);
        assert_eq!(code.account(), example.account);
        assert_eq!(code.account_end(), example.account_end);
        assert_eq!(code.account_name(), example.account_name.as_deref());
        assert_eq!(
            banks::suggested_name(code.bank_id()),
            example.suggested_name.as_deref(),
            "{}",
            example.what
        );
    }
}

#[test]
fn two_codes_of_one_account_have_the_same_account() {
    let shop: Vec<_> = examples()
        .codes
        .into_iter()
        .filter(|e| e.kind == "business")
        .map(|e| PaymentCode::read(&e.content).unwrap())
        .collect();
    assert_eq!(shop.len(), 2);
    assert_ne!(shop[0].content(), shop[1].content());
    assert!(shop[0].same_account(&shop[1]));
    let other = PaymentCode::read(&examples().codes[0].content).unwrap();
    assert!(!shop[0].same_account(&other));
}

#[test]
fn an_amount_is_put_in_and_nothing_else_changes() {
    for example in examples().codes {
        let code = PaymentCode::read(&example.content).unwrap();
        for (minor, expected) in &example.with_amount {
            let text = code.with_amount(Money(minor.parse().unwrap())).unwrap();
            assert_eq!(&text, expected, "{}", example.what);

            let changed = ["01", "54", "63"];
            let rest = |text: &str| {
                let mut all = fields(text);
                all.retain(|(id, _)| !changed.contains(&id.as_str()));
                all
            };
            assert_eq!(rest(&text), rest(&example.content), "{}", example.what);
        }
    }
}

#[test]
fn an_amount_of_nothing_gives_no_code() {
    let code = PaymentCode::read(&examples().codes[0].content).unwrap();
    assert_eq!(code.with_amount(Money(0)), None);
    assert_eq!(code.with_amount(Money(-100)), None);
}

#[test]
fn f015_sc004_another_kind_of_code_is_refused() {
    refused("not_payment_code");
}

#[test]
fn f015_sc004_a_damaged_code_is_refused() {
    refused("damaged");
}

#[test]
fn f015_sc004_a_code_of_another_country_or_currency_is_refused() {
    refused("not_philippine");
}

#[test]
fn f015_sc004_an_unknown_or_double_account_field_is_refused() {
    refused("unknown_kind");
}

#[test]
fn f015_sc004_a_code_without_an_account_is_refused() {
    refused("no_account");
}

#[test]
fn f015_sc004_a_code_for_one_payment_is_refused() {
    refused("one_payment");
}

/// Research R2: the first check that fails is the one the owner reads.
#[test]
fn f015_sc004_the_first_failing_check_is_the_refusal() {
    let last = examples()
        .refused
        .into_iter()
        .find(|r| r.reason == "one_payment")
        .unwrap();
    // Its check digits no longer fit once the country is changed.
    let damaged = last.content.replace("5802PH", "5802SG");
    let refusal = PaymentCode::read(&damaged).unwrap_err();
    assert_eq!(reason(refusal), json!("damaged"));
}

/// Texts that are no code at all must be refused, never stop the server.
#[test]
fn f015_sc004_cut_and_changed_codes_never_pass_and_never_panic() {
    for example in examples().codes {
        let chars: Vec<char> = example.content.chars().collect();
        for at in 0..chars.len() {
            let cut: String = chars[..at].iter().collect();
            assert!(PaymentCode::read(&cut).is_err(), "cut at {at}");
            for other in ['0', '9', 'ñ', '\u{0}'] {
                let mut changed = chars.clone();
                if changed[at] == other {
                    continue;
                }
                changed[at] = other;
                let changed: String = changed.into_iter().collect();
                assert!(PaymentCode::read(&changed).is_err(), "changed at {at}");
            }
        }
    }
}
