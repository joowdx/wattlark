//! Test names in Rust, vitest and Kotlin sources, as the IDs they carry.

use super::is_id;

/// The names of the test functions in a Rust source, leaving out `#[ignore]`d ones.
pub fn test_names(source: &str) -> Vec<String> {
    let (mut test, mut ignored, mut names) = (false, false, Vec::new());
    for line in source.lines().map(str::trim_start) {
        if ["#[test]", "#[tokio::test", "#[laravel::test"]
            .iter()
            .any(|a| line.starts_with(a))
        {
            test = true;
        } else if line.starts_with("#[ignore") {
            ignored = true;
        } else if let Some(name) = fn_name(line) {
            if test && !ignored {
                names.push(name.to_owned());
            }
            (test, ignored) = (false, false);
        }
    }
    names
}

/// The vitest tests in a source whose titles start `fNNN <ID> `, named as a Rust test carrying
/// that ID would be (`it('f008 AS3-1 zooms')` gives `f008_as3_1_zooms`).
pub fn js_test_names(source: &str) -> Vec<String> {
    source
        .lines()
        .filter_map(|line| {
            let line = line.trim_start();
            // The last begins the title of `it.each([…])`.
            let rest = ["it(", "test(", "])("]
                .iter()
                .find_map(|start| line.strip_prefix(start))?;
            let quote = rest.chars().next().filter(|q| "'\"`".contains(*q))?;
            let title = rest[1..].split(quote).next()?;
            let (spec, title) = title.strip_prefix('f')?.split_once(' ')?;
            let (id, rest) = title.split_once(' ')?;
            let digits = spec.len() == 3 && spec.bytes().all(|b| b.is_ascii_digit());
            let id = match id.strip_prefix("SC-") {
                Some(n) => format!("sc{n}"),
                None => id.to_ascii_lowercase().replace('-', "_"),
            };
            (digits && is_id(&title[..title.find(' ')?])).then(|| format!("f{spec}_{id}_{rest}"))
        })
        .collect()
}

/// The Android app is spec 010's, so its Kotlin tests carry 010 IDs without a prefix; a test for a
/// later spec starts with that spec (`f011_as1_6_…`).
const APP_SPEC: &str = "010";

/// The `@Test` functions in a Kotlin source, leaving out `@Ignore`d ones, named as a Rust test
/// carrying the same ID would be (`fun as1_5_retry()` gives `f010_as1_5_retry`).
pub fn kotlin_test_names(source: &str) -> Vec<String> {
    let (mut test, mut ignored, mut names) = (false, false, Vec::new());
    for mut line in source.lines().map(str::trim_start) {
        // Annotations may share the line with the function (`@Test fun sc001_…()`).
        while let Some(rest) = line.strip_prefix('@') {
            let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
            match &rest[..end] {
                "Test" => test = true,
                "Ignore" => ignored = true,
                _ => {}
            }
            line = rest[end..].trim_start();
        }
        let Some(rest) = line.strip_prefix("fun ") else {
            continue;
        };
        let end = rest
            .find(|c: char| !(c.is_alphanumeric() || c == '_'))
            .unwrap_or(rest.len());
        if test && !ignored && end > 0 {
            let name = &rest[..end];
            names.push(if has_spec(name) {
                name.to_owned()
            } else {
                format!("f{APP_SPEC}_{name}")
            });
        }
        (test, ignored) = (false, false);
    }
    names
}

/// Whether a name starts with a spec, like `f011_`.
fn has_spec(name: &str) -> bool {
    name.strip_prefix('f')
        .and_then(|rest| rest.split_once('_'))
        .is_some_and(|(spec, _)| spec.len() == 3 && spec.bytes().all(|b| b.is_ascii_digit()))
}

fn fn_name(line: &str) -> Option<&str> {
    let line = line.strip_prefix("pub ").unwrap_or(line);
    let line = line.strip_prefix("async ").unwrap_or(line);
    let rest = line.strip_prefix("fn ")?;
    let end = rest.find(|c: char| !(c.is_alphanumeric() || c == '_'))?;
    Some(&rest[..end])
}
