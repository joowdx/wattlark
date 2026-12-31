//! An app on offer, as a release leaves it beside the server (031 data-model).

use std::fs;

use app::services::OfferedApp;
use laravel::testing::prelude::*;
use serde_json::{Value, json};
use tempfile::TempDir;

pub const FILE: &[u8] = b"PK the whole app";

/// Its folder, which is gone when this is dropped.
pub struct Folder(pub TempDir);

impl Folder {
    pub fn with(description: &Value) -> Self {
        let dir = TempDir::new().unwrap();
        fs::write(dir.path().join("wattlark.apk"), FILE).unwrap();
        fs::write(dir.path().join("app.json"), description.to_string()).unwrap();
        Self(dir)
    }
}

pub fn description(version: &str) -> Value {
    json!({
        "version": version,
        "size": FILE.len(),
        "sha256": "0a".repeat(32),
        "certificate": "0b".repeat(32),
        "whats_new": ["Orders are given back in parts."],
    })
}

pub fn offer(app: &Application, version: &str) -> Folder {
    let folder = Folder::with(&description(version));
    app.swap(OfferedApp::at(folder.0.path()));
    folder
}
