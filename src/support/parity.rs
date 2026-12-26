//! The parity check (spec 007 FR-002, FR-012, US4-AS1): every acceptance ID of specs 001 to
//! 005, 007 to 011 and 013 to 022 against the test functions named after it, in Rust, vitest and
//! the Android app's Kotlin.
//!
//! The IDs are the acceptance scenarios (`1. **US1-AS1**`, 005's `1. **AS1-1**`) and success
//! criteria (`- **SC-001**`), each prefixed with its spec, since the specs number them alike. A
//! test covers the ID its name starts with:
//!   us1_as2_…  001/US1-AS2     f005_as1_3_…  005/AS1-3     f006_us4_as1_…  006/US4-AS1
//!   sc002_…    001/SC-002      f005_sc002_…  005/SC-002    f006_sc001a_…   006/SC-001a

mod test_names;

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub use test_names::{js_test_names, kotlin_test_names, test_names};

/// Spec folder prefix and the name its IDs carry. Spec 007 keeps 006's IDs under 006's name.
pub const SPECS: [(&str, &str); 21] = [
    ("001", "001"),
    ("002", "002"),
    ("003", "003"),
    ("004", "004"),
    ("005", "005"),
    ("007", "006"),
    ("008", "008"),
    ("009", "009"),
    ("010", "010"),
    ("011", "011"),
    ("013", "013"),
    ("014", "014"),
    ("015", "015"),
    ("016", "016"),
    ("017", "017"),
    ("018", "018"),
    ("019", "019"),
    ("020", "020"),
    ("021", "021"),
    ("022", "022"),
    ("023", "023"),
];

/// IDs no test can carry, because they need a person or a real meter.
#[rustfmt::skip]
pub const OWNER_GATES: [(&str, &str); 48] = [
    ("001/SC-001", "T063 bench run: 24 hours on a real P110M"),
    ("001/SC-006", "walk-through: a person timed from an empty shop to a recording meter"),
    ("001/SC-007", "T063 bench run: live power against the TP-Link app on a real P110M"),
    ("005/SC-001", "walk-through: a first-time user timed on a phone (T046)"),
    ("006/US1-AS2", "T040 bench run: an hour on a real P110M, every missing second in a gap"),
    ("006/SC-001a", "walk-through on a phone (T046)"),
    ("006/SC-003", "T040 bench run: an hour on a real P110M, every missing second in a gap"),
    ("006/US4-AS2", "needs the owner's approval of this report, then T044 and T045"),
    ("006/SC-005", "needs the owner's approval of this report, then T044"),
    ("002/SC-006", "owner gate: supervised session on real machines with a real meter"),
    ("008/SC-003", "walk-through: the owner timed finding a heater burst from a day ago (T038)"),
    ("003/SC-001", "walk-through: an attendant timed on a phone (quickstart section 4)"),
    ("004/SC-003", "walk-through: the owner timed finding an unpaid run on a phone (quickstart)"),
    ("009/SC-002", "walk-through: the owner names every machine's state from the status page (T036)"),
    ("010/SC-011", "walk-through: scrolling with ten machines running (quickstart step 15)"),
    ("010/SC-012", "walk-through: the owner compares every screen with the mock-up (quickstart step 15)"),
    ("011/SC-001", "walk-through: the owner timed selling a wash and a product (quickstart step 1)"),
    ("011/SC-004", "walk-through: the owner reads machine states at arm's length (quickstart step 6)"),
    ("011/SC-009", "walk-through: the owner compares the pages with the mock-up (quickstart step 11)"),
    ("013/SC-004", "measured on the shop's tablet: 100 waiting records sent, app open and closed (quickstart M1)"),
    ("013/SC-008", "walk-through: an attendant says what the offline app means (quickstart step 14)"),
    ("013/SC-009", "walk-through: an attendant timed unlocking with a PIN (quickstart step 7)"),
    ("014/SC-001", "walk-through: an attendant timed selling a wash and a dry with a name (quickstart step 1)"),
    ("014/SC-003", "walk-through: an attendant timed finding an order by name and by number (quickstart step 10)"),
    ("015/SC-001", "walk-through: the owner timed adding a method with its code (quickstart step 2)"),
    ("015/SC-005", "measured with real codes: three banks' apps read them with the amount (quickstart M2)"),
    ("015/SC-008", "measured with real receipts: how many numbers are read right (quickstart M3)"),
    ("016/SC-001", "walk-through: the owner timed picking an icon and a colour (quickstart, the owner's checks)"),
    ("016/SC-003", "walk-through: the owner names the icons with their names covered (quickstart, the owner's checks)"),
    ("016/SC-007", "walk-through: the owner compares the form with the mock-up (quickstart, the owner's checks)"),
    ("018/SC-001", "walk-through: the owner timed setting up a package (quickstart M1)"),
    ("018/SC-007", "walk-through: an attendant timed reading a price in a sale of the shift (quickstart M3)"),
    ("019/SC-007", "walk-through: the owner compares the pages with the mock-ups (quickstart, the owner's check)"),
    ("020/SC-001", "walk-through: the owner timed putting their logo on the site (quickstart, the owner's checks)"),
    ("020/SC-003", "walk-through: the owner compares 20 kept icons with their originals (quickstart, the owner's checks)"),
    ("020/SC-008", "walk-through: a person says whose software and whose shop it is (quickstart, the owner's checks)"),
    ("021/SC-001", "walk-through: the owner timed setting what a new service asks for (quickstart, by hand)"),
    ("021/SC-002", "walk-through: an attendant timed selling a service with a photo and a name (quickstart, by hand)"),
    ("021/SC-005", "walk-through: an attendant timed finding a pair among 10 by its photo (quickstart, by hand)"),
    ("021/SC-008", "measured on the shop's tablet: 20 real photos of shoes, their size and what can be seen (quickstart, by hand)"),
    ("021/SC-009", "measured on the shop's tablet: a list of 50 orders with photos (quickstart, by hand)"),
    ("021/SC-010", "walk-through: an attendant timed finding an order released today (quickstart, by hand)"),
    ("022/SC-002", "walk-through: the owner timed adding a meter (quickstart, by hand)"),
    ("022/SC-003", "measured with the owner's Shelly: a day's energy against its app (quickstart US3)"),
    ("022/SC-004", "measured with the owner's Shelly: the seconds of a day with a reading (quickstart US3)"),
    ("022/SC-009", "walk-through: a person who has not seen the page finds the password (quickstart, by hand)"),
    ("023/SC-001", "walk-through: the owner timed setting up the mini PC from a laptop (quickstart, the owner's check)"),
    ("023/SC-005", "read: the search for documents that still limit setup to the server machine (quickstart, Documents)"),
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
