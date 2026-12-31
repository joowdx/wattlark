//! 031 FR-008, data-model "Description of the app": a server offers its app only when the file and
//! what is said of it agree. Without one the shop runs on.

use crate::f031_common::{FILE, Folder, description};

use app::services::OfferedApp;
use app::services::app_package::AppPackage;
use serde_json::{Value, json};

fn with(field: &str, value: Value) -> Value {
    let mut said = description("0.4.0");
    said[field] = value;
    said
}

#[test]
fn f031_fr008_a_good_app_is_offered() {
    let folder = Folder::with(&description("0.4.0"));
    let offered = OfferedApp::at(folder.0.path());
    let app = offered.get().unwrap();
    assert_eq!((app.version.as_str(), app.code), ("0.4.0", 400));
    assert_eq!(std::fs::read(&app.path).unwrap(), FILE);
    assert!(offered.version("0.4.0").is_some());
    assert!(offered.version("0.4.1").is_none());
}

#[test]
fn f031_fr008_a_server_without_an_app_offers_none() {
    let empty = tempfile::tempdir().unwrap();
    assert!(OfferedApp::at(empty.path()).get().is_none());
    assert!(OfferedApp::at(&empty.path().join("none")).get().is_none());
}

#[test]
fn f031_fr008_an_app_that_is_not_as_described_is_not_offered() {
    let long = "a".repeat(121);
    let broken = [
        (with("version", json!("4")), "version"),
        (with("size", json!(FILE.len() + 1)), "size"),
        (with("sha256", json!("0a")), "sha256"),
        (with("sha256", json!("0A".repeat(32))), "sha256"),
        (with("certificate", json!("zz".repeat(32))), "certificate"),
        (with("whats_new", json!([])), "whats_new"),
        (
            with("whats_new", json!(["a", "b", "c", "d", "e", "f"])),
            "whats_new",
        ),
        (with("whats_new", json!([long])), "whats_new"),
        (with("whats_new", json!([" "])), "whats_new"),
        (with("whats_new", Value::Null), "invalid type"),
    ];
    for (said, reason) in broken {
        let folder = Folder::with(&said);
        let error = AppPackage::read(folder.0.path()).unwrap_err();
        assert!(error.contains(reason), "{said}: {error}");
        assert!(OfferedApp::at(folder.0.path()).get().is_none(), "{said}");
    }
}

#[test]
fn f031_fr008_a_description_without_its_file_is_not_offered() {
    let folder = Folder::with(&description("0.4.0"));
    std::fs::remove_file(folder.0.path().join("wattlark.apk")).unwrap();
    assert!(OfferedApp::at(folder.0.path()).get().is_none());
}
