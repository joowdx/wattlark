//! The one version number of a release (031 R2). The app sends its code, people read its name; the
//! app and its build work it out by the same rule (`tests/fixtures/app_versions.json`).

/// Codes below this are of apps from before the shared number. They have no other name.
const FIRST: i64 = 100;
/// Android takes no higher code.
const LAST: i64 = 2_100_000_000;

/// The server's own version, which is also the newest app that it supports.
pub const SERVER: &str = env!("CARGO_PKG_VERSION");

/// `major * 10000 + minor * 100 + patch`; `None` for what is no version.
pub fn code_of(name: &str) -> Option<i64> {
    let numbers: Vec<i64> = name.split('.').map(number).collect::<Option<_>>()?;
    let [major, minor @ 0..=99, patch @ 0..=99] = numbers[..] else {
        return None;
    };
    let code = major.checked_mul(10_000)? + minor * 100 + patch;
    (FIRST..=LAST).contains(&code).then_some(code)
}

pub fn name_of(code: i64) -> String {
    if code < FIRST {
        return code.to_string();
    }
    format!("{}.{}.{}", code / 10_000, code / 100 % 100, code % 100)
}

/// Only as it is written in a version: no sign and no zero in front.
fn number(part: &str) -> Option<i64> {
    let n: i64 = part.parse().ok()?;
    (n >= 0 && n.to_string() == part).then_some(n)
}
