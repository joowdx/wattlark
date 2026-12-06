//! 003 research R3: amounts are whole centavos, typed like `1240.50` and shown as `₱1,240.50`.

use app::support::Money;

#[test]
fn parses_whole_and_two_decimal_amounts() {
    for (text, minor) in [
        ("0", 0),
        ("1240", 124_000),
        ("1240.5", 124_050),
        ("1240.50", 124_050),
        ("0.05", 5),
        ("60.00", 6_000),
    ] {
        assert_eq!(Money::parse(text), Some(Money(minor)), "input {text:?}");
    }
}

#[test]
fn refuses_signs_separators_symbols_and_extra_decimals() {
    for text in [
        "1,240",
        "-5",
        "+5",
        "1.234",
        "₱5",
        "",
        " 5 ",
        "5.",
        ".5",
        "1e3",
        "12a",
        "1 240",
        "99999999999999999999",
    ] {
        assert_eq!(Money::parse(text), None, "accepted {text:?}");
    }
}

#[test]
fn formats_with_the_currency_symbol_and_thousands() {
    assert_eq!(Money(124_050).format("PHP"), "₱1,240.50");
    assert_eq!(Money(0).format("PHP"), "₱0.00");
    assert_eq!(Money(5).format("PHP"), "₱0.05");
    assert_eq!(Money(6_000).format("PHP"), "₱60.00");
    assert_eq!(Money(123_456_789_012).format("PHP"), "₱1,234,567,890.12");
    assert_eq!(Money(-2_000).format("PHP"), "-₱20.00");
    assert_eq!(Money(150).format("USD"), "$1.50");
    assert_eq!(Money(150).format("SGD"), "SGD 1.50");
}

#[test]
fn checked_math_refuses_overflow() {
    assert_eq!(Money(6_000).checked_add(Money(1_500)), Some(Money(7_500)));
    assert_eq!(Money(6_000).checked_mul(3), Some(Money(18_000)));
    assert_eq!(Money(i64::MAX).checked_add(Money(1)), None);
    assert_eq!(Money(i64::MAX / 2 + 1).checked_mul(2), None);
}

#[test]
fn round_trips_through_its_plain_text() {
    assert_eq!(Money(124_050).to_string(), "1240.50");
    assert_eq!(Money::parse(&Money(5).to_string()), Some(Money(5)));
}
