//! 031 FR-018, research R2: one version number for the server and its app. The app's own tests read
//! the same examples.

use app::support::app_version::{SERVER, code_of, name_of};
use serde::Deserialize;

#[derive(Deserialize)]
struct Examples {
    versions: Vec<Example>,
    from_before: Vec<Example>,
    no_version: Vec<String>,
}

#[derive(Deserialize)]
struct Example {
    name: String,
    code: i64,
}

fn examples() -> Examples {
    serde_json::from_str(include_str!("fixtures/app_versions.json")).unwrap()
}

#[test]
fn f031_fr018_a_version_and_its_code_are_the_same_number() {
    for Example { name, code } in examples().versions {
        assert_eq!(code_of(&name), Some(code), "{name}");
        assert_eq!(name_of(code), name);
    }
}

#[test]
fn f031_fr018_an_app_from_before_is_called_by_its_number() {
    for Example { name, code } in examples().from_before {
        assert_eq!(name_of(code), name);
    }
}

#[test]
fn f031_fr018_what_is_no_version_has_no_code() {
    for name in examples().no_version {
        assert_eq!(code_of(&name), None, "{name:?}");
    }
}

#[test]
fn f031_fr018_the_server_has_a_version() {
    assert!(code_of(SERVER).is_some(), "{SERVER}");
}
