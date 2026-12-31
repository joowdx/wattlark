//! 007 US4-AS1 with 006 US1-AS1, US2-AS1 and SC-001: every acceptance ID of specs 001, 002,
//! 003, 004, 005, 007, 008, 009, 010, 011, 013, 014, 015, 016, 017, 018, 019, 020, 021, 022,
//! 024, 025, 026, 027, 028, 030 and 031 has a test named after it (Kotlin ones too), or is an owner gate.
//! Then `wattlark:parity` itself. Fixture test sources are arrays of quoted lines, so the check of this
//! very file does not read them as tests.

use std::fs;
use std::path::{Path, PathBuf};

use app::support::parity::{
    Coverage, Report, check, id_of, js_test_names, kotlin_test_names, read, spec_ids, test_names,
};
use laravel::testing::TestCommandResult;
use laravel::testing::prelude::*;

fn real() -> Report {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    read(
        &root.join("specs"),
        &root.join("tests"),
        &root.join("resources/js/__tests__"),
        &root.join("android/app/src"),
    )
    .expect("read the specs and tests")
}

/// The IDs of `spec` for which `uncovered` holds; `scenarios` leaves out the success criteria.
fn ids_of(
    report: &Report,
    spec: &str,
    scenarios: bool,
    uncovered: fn(&Coverage) -> bool,
) -> Vec<String> {
    let ids: Vec<_> = report
        .rows
        .iter()
        .filter(|(id, _)| id.starts_with(&format!("{spec}/")))
        .filter(|(id, _)| !(scenarios && id.contains("/SC-")))
        .collect();
    assert!(!ids.is_empty(), "no IDs read from spec {spec}");
    ids.into_iter()
        .filter(|(_, c)| uncovered(c))
        .map(|(id, _)| id.clone())
        .collect()
}

fn untested(c: &Coverage) -> bool {
    !matches!(c, Coverage::Tests(_))
}

fn missing(c: &Coverage) -> bool {
    *c == Coverage::Missing
}

#[test]
fn f006_us1_as1_every_001_acceptance_id_has_a_test() {
    assert_eq!(ids_of(&real(), "001", true, untested), Vec::<String>::new());
}

#[test]
fn f006_us2_as1_every_005_acceptance_id_has_a_test() {
    assert_eq!(ids_of(&real(), "005", true, untested), Vec::<String>::new());
}

#[test]
fn f006_sc001_every_001_and_005_id_is_tested_or_an_owner_gate() {
    let report = real();
    assert_eq!(ids_of(&report, "001", false, missing), Vec::<String>::new());
    assert_eq!(ids_of(&report, "005", false, missing), Vec::<String>::new());
}

#[test]
fn parity_every_009_acceptance_id_has_a_test_or_is_an_owner_gate() {
    assert_eq!(ids_of(&real(), "009", true, untested), Vec::<String>::new());
    assert_eq!(ids_of(&real(), "009", false, missing), Vec::<String>::new());
}

#[test]
fn parity_every_003_004_and_008_acceptance_id_has_a_test_or_is_an_owner_gate() {
    for spec in ["003", "004", "008"] {
        assert_eq!(ids_of(&real(), spec, true, untested), Vec::<String>::new());
        assert_eq!(ids_of(&real(), spec, false, missing), Vec::<String>::new());
    }
}

#[test]
fn parity_every_010_acceptance_id_has_a_test_or_is_an_owner_gate() {
    assert_eq!(ids_of(&real(), "010", true, untested), Vec::<String>::new());
    assert_eq!(ids_of(&real(), "010", false, missing), Vec::<String>::new());
}

#[test]
fn parity_every_011_acceptance_id_has_a_test_or_is_an_owner_gate() {
    assert_eq!(ids_of(&real(), "011", true, untested), Vec::<String>::new());
    assert_eq!(ids_of(&real(), "011", false, missing), Vec::<String>::new());
}

#[test]
fn parity_every_014_acceptance_id_has_a_test_or_is_an_owner_gate() {
    assert_eq!(ids_of(&real(), "014", true, untested), Vec::<String>::new());
    assert_eq!(ids_of(&real(), "014", false, missing), Vec::<String>::new());
}

#[test]
fn parity_every_015_acceptance_id_has_a_test_or_is_an_owner_gate() {
    assert_eq!(ids_of(&real(), "015", true, untested), Vec::<String>::new());
    assert_eq!(ids_of(&real(), "015", false, missing), Vec::<String>::new());
}

#[test]
fn parity_every_016_acceptance_id_has_a_test_or_is_an_owner_gate() {
    assert_eq!(ids_of(&real(), "016", true, untested), Vec::<String>::new());
    assert_eq!(ids_of(&real(), "016", false, missing), Vec::<String>::new());
}

#[test]
fn parity_every_017_acceptance_id_has_a_test_or_is_an_owner_gate() {
    assert_eq!(ids_of(&real(), "017", true, untested), Vec::<String>::new());
    assert_eq!(ids_of(&real(), "017", false, missing), Vec::<String>::new());
}

#[test]
fn parity_every_018_acceptance_id_has_a_test_or_is_an_owner_gate() {
    assert_eq!(ids_of(&real(), "018", true, untested), Vec::<String>::new());
    assert_eq!(ids_of(&real(), "018", false, missing), Vec::<String>::new());
}

#[test]
fn parity_every_019_acceptance_id_has_a_test_or_is_an_owner_gate() {
    assert_eq!(ids_of(&real(), "019", true, untested), Vec::<String>::new());
    assert_eq!(ids_of(&real(), "019", false, missing), Vec::<String>::new());
}

#[test]
fn parity_every_020_acceptance_id_has_a_test_or_is_an_owner_gate() {
    assert_eq!(ids_of(&real(), "020", true, untested), Vec::<String>::new());
    assert_eq!(ids_of(&real(), "020", false, missing), Vec::<String>::new());
}

#[test]
fn parity_every_021_acceptance_id_has_a_test_or_is_an_owner_gate() {
    assert_eq!(ids_of(&real(), "021", true, untested), Vec::<String>::new());
    assert_eq!(ids_of(&real(), "021", false, missing), Vec::<String>::new());
}

#[test]
fn parity_every_022_acceptance_id_has_a_test_or_is_an_owner_gate() {
    assert_eq!(ids_of(&real(), "022", true, untested), Vec::<String>::new());
    assert_eq!(ids_of(&real(), "022", false, missing), Vec::<String>::new());
}

#[test]
fn parity_every_023_acceptance_id_has_a_test_or_is_an_owner_gate() {
    assert_eq!(ids_of(&real(), "023", true, untested), Vec::<String>::new());
    assert_eq!(ids_of(&real(), "023", false, missing), Vec::<String>::new());
}

#[test]
fn parity_every_024_acceptance_id_has_a_test_or_is_an_owner_gate() {
    assert_eq!(ids_of(&real(), "024", true, untested), Vec::<String>::new());
    assert_eq!(ids_of(&real(), "024", false, missing), Vec::<String>::new());
}

#[test]
fn parity_every_025_acceptance_id_has_a_test_or_is_an_owner_gate() {
    assert_eq!(ids_of(&real(), "025", true, untested), Vec::<String>::new());
    assert_eq!(ids_of(&real(), "025", false, missing), Vec::<String>::new());
}

#[test]
fn parity_every_027_acceptance_id_has_a_test_or_is_an_owner_gate() {
    assert_eq!(ids_of(&real(), "027", true, untested), Vec::<String>::new());
    assert_eq!(ids_of(&real(), "027", false, missing), Vec::<String>::new());
}

#[test]
fn parity_every_028_acceptance_id_has_a_test_or_is_an_owner_gate() {
    assert_eq!(ids_of(&real(), "028", true, untested), Vec::<String>::new());
    assert_eq!(ids_of(&real(), "028", false, missing), Vec::<String>::new());
}

#[test]
fn parity_every_030_acceptance_id_has_a_test_or_is_an_owner_gate() {
    assert_eq!(ids_of(&real(), "030", true, untested), Vec::<String>::new());
    assert_eq!(ids_of(&real(), "030", false, missing), Vec::<String>::new());
}

#[test]
fn parity_every_031_acceptance_id_has_a_test_or_is_an_owner_gate() {
    assert_eq!(ids_of(&real(), "031", true, untested), Vec::<String>::new());
    assert_eq!(ids_of(&real(), "031", false, missing), Vec::<String>::new());
}

#[test]
fn parity_kotlin_tests_carry_010_ids_unless_they_name_a_spec() {
    let source = [
        "class SaleTest {",
        "    @Test",
        "    fun as1_5_retry_reuses_submit_key() = runTest {",
        "    @Test fun sc001_sale_in_at_most_8_taps() {",
        "    @Ignore",
        "    @Test",
        "    fun as1_6_ignored() {",
        "    private fun as9_9_helper() {",
        "    @Test",
        "    fun plain_test() {",
        "    @Test",
        "    fun f011_as1_6_owner_mark() {",
        "    @Test",
        "    fun f013_as3_2_sent_once() {",
    ]
    .join("\n");
    let names = kotlin_test_names(&source);
    assert_eq!(
        names,
        [
            "f010_as1_5_retry_reuses_submit_key",
            "f010_sc001_sale_in_at_most_8_taps",
            "f010_plain_test",
            "f011_as1_6_owner_mark",
            "f013_as3_2_sent_once",
        ]
    );
    let ids: Vec<_> = names.iter().filter_map(|n| id_of(n)).collect();
    assert_eq!(ids, ["010/AS1-5", "010/SC-001", "011/AS1-6", "013/AS3-2"]);
}

#[test]
fn parity_vitest_titles_carry_their_spec_and_id() {
    let source = [
        "describe('zoom', () => {",
        "    it('f008 AS3-1 zooming in keeps the anchor', () => {",
        "    it(\"f008 US1-AS2 double quotes\", () => {",
        "    test('f008 SC-005 1,000 sequences', () => {",
        "    it('AS3-2 no spec, so no ID', () => {",
        "    it.skip('f008 AS3-3 skipped', () => {",
        "    it('plain title', () => {",
        "    ])('f008 AS3-4 each of: %s', (one) => {",
    ]
    .join("\n");
    let names = js_test_names(&source);
    assert_eq!(
        names,
        [
            "f008_as3_1_zooming in keeps the anchor",
            "f008_us1_as2_double quotes",
            "f008_sc005_1,000 sequences",
            "f008_as3_4_each of: %s",
        ]
    );
    let ids: Vec<_> = names.iter().filter_map(|n| id_of(n)).collect();
    assert_eq!(ids, ["008/AS3-1", "008/US1-AS2", "008/SC-005", "008/AS3-4"]);
}

#[test]
fn f006_us4_as1_every_id_is_mapped_and_every_named_id_is_listed() {
    let report = real();
    assert!(report.rows.iter().any(|(id, _)| id == "006/US4-AS1"));
    assert_eq!(report.missing(), Vec::<&str>::new());
    assert_eq!(
        report.unknown,
        Vec::<String>::new(),
        "tests name IDs no spec lists"
    );
    assert_eq!(report.stale_gates, Vec::<String>::new());
}

const SPEC_001: &str = "# Fixture spec 001\n\n\
    1. **US1-AS1** — **Given** a thing, **When** done, **Then** it works.\n\
    2. **US1-AS2** — **Given** another thing, **Then** see also **US1-AS1** (a mention).\n\
    \t10. **US1-AS3**: not bold-first? It is, indented.\n\
    * **US9-AS9** is not a numbered or dashed item.\n\
    3.**US8-AS8** has no space.\n\n\
    - **SC-001**: first criterion.\n\
    - **SC-002**: second criterion, like **SC-001**.\n\
    - **FR-001**: requirements are not acceptance IDs.\n\
    - **SC-003ab**: not an ID.\n";
const SPEC_005: &str =
    "# Fixture spec 005\n\n1. **AS1-1** **Given** a screen.\n\n- **SC-001**: x.\n";
const SPEC_007: &str = "# Fixture spec 007\n\n1. **US1-AS1** — parity.\n\n\
    - **SC-001**: every ID passes.\n- **SC-001a**: the walk-through passes.\n";

#[test]
fn f006_us4_as1_spec_ids_are_numbered_scenarios_and_criteria_once_each() {
    assert_eq!(
        spec_ids(SPEC_001),
        ["US1-AS1", "US1-AS2", "US1-AS3", "SC-001", "SC-002"]
    );
    assert_eq!(spec_ids(SPEC_005), ["AS1-1", "SC-001"]);
    assert_eq!(spec_ids(SPEC_007), ["US1-AS1", "SC-001", "SC-001a"]);
}

#[test]
fn f006_us4_as1_a_test_name_carries_its_spec_and_id() {
    for (name, id) in [
        ("us1_as2_records", Some("001/US1-AS2")),
        ("sc002_twenty_meters", Some("001/SC-002")),
        ("f001_sc008_edited_data_is_caught", Some("001/SC-008")),
        ("f005_as1_3_home", Some("005/AS1-3")),
        ("as1_3_home", Some("005/AS1-3")),
        ("f005_sc002_setup", Some("005/SC-002")),
        ("f006_us4_as1_all_covered", Some("006/US4-AS1")),
        ("f006_sc001a_walk", Some("006/SC-001a")),
        ("f001_fr004_requirement", None),
        ("us4_two_meters_swap_addresses", None),
        ("sc0012_four_digits", None),
        ("sc001ab_two_letters", None),
        ("f0055_us1_as1_bad_prefix", None),
        ("us1_as1", None),
        ("unrelated_helper_test", None),
    ] {
        assert_eq!(id_of(name).as_deref(), id, "{name}");
    }
}

const SOURCE: [&str; 17] = [
    "#[test]",
    "fn us1_as1_registers() {}",
    "#[laravel::test(app = support::app)]",
    "async fn us1_as1_dataset(app: Application) {}",
    "#[tokio::test]",
    "pub async fn us1_as2_records() {}",
    "#[test]",
    "fn sc002_second() {}",
    "fn sc001_a_helper_is_not_a_test() {}",
    "#[laravel::test]",
    "#[ignore]",
    "async fn f005_as1_1_ignored(app: Application) {}",
    "#[test]",
    "fn f006_us1_as1_parity() {}",
    "#[test]",
    "fn f006_sc001_all_pass() {}",
    "fn unrelated() {}",
];

#[test]
fn f006_us4_as1_only_tests_that_run_count() {
    assert_eq!(
        test_names(&SOURCE.join("\n")),
        [
            "us1_as1_registers",
            "us1_as1_dataset",
            "us1_as2_records",
            "sc002_second",
            "f006_us1_as1_parity",
            "f006_sc001_all_pass",
        ]
    );
}

#[test]
fn f006_us4_as1_missing_unknown_and_gated_ids_are_told_apart() {
    let ids = ["001/US1-AS1", "001/SC-001", "001/SC-002"].map(String::from);
    let tests = ["us1_as1_registers", "us3_as5_unlisted", "sc001_also_tested"].map(String::from);
    let report = check(
        &ids,
        &tests,
        &[("001/SC-001", "a person"), ("001/SC-009", "x")],
    );

    let tested = Coverage::Tests(vec!["us1_as1_registers".into()]);
    assert_eq!(report.rows[0], ("001/US1-AS1".into(), tested));
    assert_eq!(report.rows[1].1, Coverage::Gate("a person".into()));
    assert_eq!(report.missing(), ["001/SC-002"]);
    assert_eq!(report.unknown, ["001/US3-AS5"]);
    assert_eq!(report.stale_gates, ["001/SC-009"]);
}

/// Spec folders with the fixture specs, and `tests/nested/x.rs` holding `source`.
fn tree(source: &[&str], specs: &[(&str, &str)]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("temp dir");
    for (folder, text) in specs {
        let spec = dir.path().join("specs").join(folder);
        fs::create_dir_all(&spec).unwrap();
        fs::write(spec.join("spec.md"), text).unwrap();
    }
    fs::create_dir_all(dir.path().join("tests/nested")).unwrap();
    fs::write(dir.path().join("tests/nested/x.rs"), source.join("\n")).unwrap();
    dir
}

const SPECS: [(&str, &str); 28] = [
    ("001-core", SPEC_001),
    ("002-cycles", "# Fixture spec 002\n"),
    ("003-pos", "# Fixture spec 003\n"),
    ("004-recon", "# Fixture spec 004\n"),
    ("005-ui", SPEC_005),
    ("007-rust", SPEC_007),
    ("008-nav", "# Fixture spec 008\n"),
    ("009-states", "# Fixture spec 009\n"),
    ("010-app", "# Fixture spec 010\n"),
    ("011-look", "# Fixture spec 011\n"),
    ("013-offline", "# Fixture spec 013\n"),
    ("014-queue", "# Fixture spec 014\n"),
    ("015-payment", "# Fixture spec 015\n"),
    ("016-icons", "# Fixture spec 016\n"),
    ("017-running", "# Fixture spec 017\n"),
    ("018-packages", "# Fixture spec 018\n"),
    ("019-setup", "# Fixture spec 019\n"),
    ("020-icon", "# Fixture spec 020\n"),
    ("021-photos", "# Fixture spec 021\n"),
    ("022-meters", "# Fixture spec 022\n"),
    ("023-remote", "# Fixture spec 023\n"),
    ("024-add-ons", "# Fixture spec 024\n"),
    ("025-variants", "# Fixture spec 025\n"),
    ("026-payments", "# Fixture spec 026\n"),
    ("027-supplies", "# Fixture spec 027\n"),
    ("028-queues", "# Fixture spec 028\n"),
    ("030-delete", "# Fixture spec 030\n"),
    ("031-app-update", "# Fixture spec 031\n"),
];

async fn parity(app: &Application, dir: &Path) -> TestCommandResult {
    let at = |sub: &str| dir.join(sub).display().to_string();
    app.command_args([
        "wattlark:parity",
        "--specs",
        &at("specs"),
        "--tests",
        &at("tests"),
        "--js-tests",
        &at("js"),
        "--app-tests",
        &at("app"),
    ])
    .await
}

#[laravel::test]
async fn f006_us4_as1_all_covered_exits_0(app: Application) {
    let mut source = SOURCE.to_vec();
    source.extend(["#[test]", "fn us1_as3_x() {}", "#[test]", "fn as1_1_x() {}"]);
    let dir = tree(&source, &SPECS);

    parity(&app, dir.path())
        .await
        .assert_successful()
        .assert_output_contains("001/US1-AS1  us1_as1_registers, us1_as1_dataset")
        .assert_output_contains("001/SC-001   owner gate: T063 bench run")
        .assert_output_contains("006/SC-001   f006_sc001_all_pass")
        .assert_output_contains("10 IDs: 7 mapped, 3 owner gates, 0 missing")
        .assert_error_output_missing("missing:");
}

#[laravel::test]
async fn f006_us4_as1_missing_id_exits_1_and_is_listed(app: Application) {
    let dir = tree(&SOURCE, &SPECS);

    parity(&app, dir.path())
        .await
        .assert_exit_code(1)
        .assert_output_contains("001/US1-AS3  MISSING")
        .assert_output_contains("005/AS1-1    MISSING")
        .assert_error_output_contains("missing: 001/US1-AS3, 005/AS1-1");
}

#[laravel::test]
async fn f006_us4_as1_without_a_spec_folder_refuses(app: Application) {
    let dir = tree(&SOURCE, &SPECS[..5]);

    parity(&app, dir.path())
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("no spec 007 under")
        .assert_output_missing("IDs:");
}
