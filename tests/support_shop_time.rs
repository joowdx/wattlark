//! 008 R1: a window's ends typed as local date-times in the shop's zone, and a day's step.
use app::support::shop_time;

const ZONE: &str = "Asia/Manila";

#[test]
fn local_date_times_read_as_instants_in_the_zone() {
    let ms = shop_time::local_ms("2026-12-05T16:00", ZONE).unwrap();
    assert_eq!(ms, 1_796_457_600_000);
    assert_eq!(
        shop_time::local_ms("2026-12-05T16:00:30", ZONE),
        Some(ms + 30_000)
    );
}

#[test]
fn only_the_two_shapes_are_date_times() {
    for bad in [
        "",
        "2026-12-05",
        "2026-12-05 16:00",
        "2026-12-05T16",
        "2026-13-05T16:00",
        "2026-12-05T25:00",
        "2026-12-05T16:00:00.5",
        "x026-12-05T16:00",
        "2026-12-05T16:00Z",
    ] {
        assert_eq!(shop_time::local_ms(bad, ZONE), None, "{bad}");
    }
}

#[test]
fn instants_print_back_as_local_text_with_seconds() {
    let ms = shop_time::local_ms("2026-12-05T16:00:30", ZONE).unwrap();
    assert_eq!(
        shop_time::local_text(ms, ZONE).unwrap(),
        "2026-12-05T16:00:30"
    );
    assert_eq!(
        shop_time::local_text(ms + 999, ZONE).unwrap(),
        "2026-12-05T16:00:30"
    );
}

#[test]
fn a_day_step_keeps_the_local_time_of_day() {
    let zone = "America/New_York";
    let before = shop_time::local_ms("2026-11-01T00:30", zone).unwrap();
    let after = shop_time::add_days(before, 1, zone).unwrap();
    assert_eq!(
        shop_time::local_text(after, zone).unwrap(),
        "2026-11-02T00:30:00"
    );
    assert_eq!(after - before, 25 * 3_600_000);
    let back = shop_time::add_days(after, -1, zone).unwrap();
    assert_eq!(back, before);
}
