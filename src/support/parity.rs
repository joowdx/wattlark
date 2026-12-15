//! The parity check (spec 007 FR-002, FR-012, US4-AS1): every acceptance ID of specs 001, 002,
//! 003, 004, 005, 007, 008, 009 and 010 against the test functions named after it, in Rust,
//! vitest and the Android app's Kotlin.
//!
//! The IDs are the acceptance scenarios (`1. **US1-AS1**`, 005's `1. **AS1-1**`) and success
//! criteria (`- **SC-001**`), each prefixed with its spec, since the specs number them alike. A
//! test covers the ID its name starts with:
//!
//!   us1_as2_…  001/US1-AS2     f005_as1_3_…  005/AS1-3     f006_us4_as1_…  006/US4-AS1
//!   sc002_…    001/SC-002      f005_sc002_…  005/SC-002    f006_sc001a_…   006/SC-001a

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Spec folder prefix and the name its IDs carry. Spec 007 keeps 006's IDs under 006's name.
pub const SPECS: [(&str, &str); 9] = [
    ("001", "001"),
    ("002", "002"),
    ("003", "003"),
    ("004", "004"),
    ("005", "005"),
    ("007", "006"),
    ("008", "008"),
    ("009", "009"),
    ("010", "010"),
];

/// IDs no test can carry, because they need a person or a real plug.
#[rustfmt::skip]
pub const OWNER_GATES: [(&str, &str); 14] = [
    ("001/SC-001", "T063 bench run: 24 hours on a real P110M"),
    ("001/SC-006", "walk-through: a person timed from an empty shop to a recording plug"),
    ("001/SC-007", "T063 bench run: live power against the TP-Link app on a real P110M"),
    ("005/SC-001", "walk-through: a first-time user timed on a phone (T046)"),
    ("006/US1-AS2", "T040 bench run: an hour on a real P110M, every missing second in a gap"),
    ("006/SC-001a", "walk-through on a phone (T046)"),
    ("006/SC-003", "T040 bench run: an hour on a real P110M, every missing second in a gap"),
    ("006/US4-AS2", "needs the owner's approval of this report, then T044 and T045"),
    ("006/SC-005", "needs the owner's approval of this report, then T044"),
    ("002/SC-006", "owner gate: supervised session on real machines with a real plug"),
    ("008/SC-003", "walk-through: the owner timed finding a heater burst from a day ago (T038)"),
    ("003/SC-001", "walk-through: an attendant timed on a phone (quickstart section 4)"),
    ("004/SC-003", "walk-through: the owner timed finding an unpaid run on a phone (quickstart)"),
    ("009/SC-002", "walk-through: the owner names every machine's state from the status page (T036)"),
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Coverage {
    Tests(Vec<String>),
    Gate(String),
    Missing,
}

#[derive(Debug, Default)]
pub struct Report {
    pub rows: Vec<(String, Coverage)>,
    /// IDs that tests name but no spec lists.
    pub unknown: Vec<String>,
    /// Owner gates that name an ID no spec lists.
    pub stale_gates: Vec<String>,
}

impl Report {
    pub fn missing(&self) -> Vec<&str> {
        self.rows
            .iter()
            .filter(|(_, c)| *c == Coverage::Missing)
            .map(|(id, _)| id.as_str())
            .collect()
    }

    pub fn count(&self, kind: fn(&Coverage) -> bool) -> usize {
        self.rows.iter().filter(|(_, c)| kind(c)).count()
    }
}

/// The spec's IDs in order of appearance, each once.
pub fn spec_ids(markdown: &str) -> Vec<String> {
    let mut ids: Vec<String> = Vec::new();
    for line in markdown.lines() {
        let item = line.trim_start_matches([' ', '\t']);
        let rest = match item.strip_prefix('-') {
            Some(rest) => rest,
            None => {
                let digits = item.find(|c: char| !c.is_ascii_digit()).unwrap_or(0);
                match item[digits..].strip_prefix('.') {
                    Some(rest) if digits > 0 => rest,
                    _ => continue,
                }
            }
        };
        if !rest.starts_with([' ', '\t']) {
            continue;
        }
        let bold = rest.trim_start_matches([' ', '\t']);
        let Some(id) = bold.strip_prefix("**").and_then(|b| b.split_once("**")) else {
            continue;
        };
        if is_id(id.0) && !ids.iter().any(|known| known == id.0) {
            ids.push(id.0.to_owned());
        }
    }
    ids
}

fn is_id(s: &str) -> bool {
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    if let Some(sc) = s.strip_prefix("SC-") {
        let n = sc.trim_end_matches(|c: char| c.is_ascii_lowercase());
        return digits(n) && sc.len() - n.len() <= 1;
    }
    let pair = |s: &str, sep: &str| {
        s.split_once(sep)
            .is_some_and(|(a, b)| digits(a) && digits(b))
    };
    s.strip_prefix("US").is_some_and(|us| pair(us, "-AS"))
        || s.strip_prefix("AS").is_some_and(|r#as| pair(r#as, "-"))
}

/// The spec-prefixed ID a test name starts with.
pub fn id_of(name: &str) -> Option<String> {
    let (spec, rest) = match name.strip_prefix('f').and_then(|r| r.split_at_checked(3)) {
        Some((spec, rest)) if spec.bytes().all(|b| b.is_ascii_digit()) && rest.starts_with('_') => {
            (Some(spec), &rest[1..])
        }
        _ => (None, name),
    };
    if let Some(sc) = rest.strip_prefix("sc") {
        let (n, tail) = number(sc)?;
        let (letter, tail) = match tail.strip_prefix(|c: char| c.is_ascii_lowercase()) {
            Some(rest) => (&tail[..1], rest),
            None => ("", tail),
        };
        return (n.len() == 3 && tail.starts_with('_'))
            .then(|| format!("{}/SC-{n}{letter}", spec.unwrap_or("001")));
    }
    if let Some(r#as) = rest.strip_prefix("as") {
        let (story, tail) = number(r#as)?;
        let (scenario, tail) = number(tail.strip_prefix('_')?)?;
        return tail
            .starts_with('_')
            .then(|| format!("{}/AS{story}-{scenario}", spec.unwrap_or("005")));
    }
    let (story, tail) = number(rest.strip_prefix("us")?)?;
    let (scenario, tail) = number(tail.strip_prefix("_as")?)?;
    tail.starts_with('_')
        .then(|| format!("{}/US{story}-AS{scenario}", spec.unwrap_or("001")))
}

/// The leading digits of `s` and the rest, or `None` without any.
fn number(s: &str) -> Option<(&str, &str)> {
    let end = s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len());
    (end > 0).then(|| s.split_at(end))
}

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
            let rest = line.strip_prefix("it(").or(line.strip_prefix("test("))?;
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

/// The Android app is spec 010's, so its Kotlin tests carry 010 IDs without a prefix.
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
            names.push(format!("f{APP_SPEC}_{}", &rest[..end]));
        }
        (test, ignored) = (false, false);
    }
    names
}

fn fn_name(line: &str) -> Option<&str> {
    let line = line.strip_prefix("pub ").unwrap_or(line);
    let line = line.strip_prefix("async ").unwrap_or(line);
    let rest = line.strip_prefix("fn ")?;
    let end = rest.find(|c: char| !(c.is_alphanumeric() || c == '_'))?;
    Some(&rest[..end])
}

/// Every ID against the tests that carry it, an owner gate before any test.
pub fn check(ids: &[String], tests: &[String], gates: &[(&str, &str)]) -> Report {
    let mut report = Report::default();
    let carried: Vec<(String, &String)> = tests
        .iter()
        .filter_map(|name| id_of(name).map(|id| (id, name)))
        .collect();
    for id in ids {
        let gate = gates.iter().find(|(gated, _)| gated == id);
        let names: Vec<String> = carried
            .iter()
            .filter(|(carries, _)| carries == id)
            .map(|(_, name)| (*name).clone())
            .collect();
        let coverage = match (gate, names.is_empty()) {
            (Some((_, why)), _) => Coverage::Gate((*why).to_owned()),
            (None, false) => Coverage::Tests(names),
            (None, true) => Coverage::Missing,
        };
        report.rows.push((id.clone(), coverage));
    }
    for (id, _) in &carried {
        if !ids.contains(id) && !report.unknown.contains(id) {
            report.unknown.push(id.clone());
        }
    }
    report.stale_gates = gates
        .iter()
        .filter(|(id, _)| !ids.iter().any(|known| known == id))
        .map(|(id, _)| (*id).to_owned())
        .collect();
    report
}

/// The check over the spec folders under `specs`, every `.rs` file under `tests`, every
/// `.test.ts(x)` file under `js_tests` and every `.kt` file under `app_tests`; the last two may be
/// absent.
pub fn read(specs: &Path, tests: &Path, js_tests: &Path, app_tests: &Path) -> io::Result<Report> {
    let mut ids = Vec::new();
    for (folder, name) in SPECS {
        let spec = spec_file(specs, folder)?.ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                format!("no spec {folder} under {}", specs.display()),
            )
        })?;
        let markdown = fs::read_to_string(spec)?;
        ids.extend(
            spec_ids(&markdown)
                .into_iter()
                .map(|id| format!("{name}/{id}")),
        );
    }
    let mut names = Vec::new();
    for file in files(tests, &[".rs"])? {
        names.extend(test_names(&fs::read_to_string(file)?));
    }
    if js_tests.is_dir() {
        for file in files(js_tests, &[".test.ts", ".test.tsx"])? {
            names.extend(js_test_names(&fs::read_to_string(file)?));
        }
    }
    if app_tests.is_dir() {
        for file in files(app_tests, &[".kt"])? {
            names.extend(kotlin_test_names(&fs::read_to_string(file)?));
        }
    }
    Ok(check(&ids, &names, &OWNER_GATES))
}

fn spec_file(specs: &Path, folder: &str) -> io::Result<Option<PathBuf>> {
    let mut found: Vec<PathBuf> = fs::read_dir(specs)?
        .filter_map(Result::ok)
        .filter(|e| {
            e.file_name()
                .to_string_lossy()
                .starts_with(&format!("{folder}-"))
        })
        .map(|e| e.path().join("spec.md"))
        .filter(|p| p.is_file())
        .collect();
    found.sort();
    Ok(found.into_iter().next())
}

fn files(dir: &Path, endings: &[&str]) -> io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            files.extend(self::files(&path, endings)?);
        } else if endings.iter().any(|e| path.to_string_lossy().ends_with(e)) {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}
