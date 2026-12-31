//! The app that belongs to this server, as the devices get it (031 R1). The release puts the file
//! beside the server with a description, `app.json`; nothing here changes either.

use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::support::app_version;

const FILE: &str = "wattlark.apk";
const DESCRIPTION: &str = "app.json";

/// What `app.json` says of the file beside it (031 data-model).
#[derive(Debug, Clone, Deserialize)]
pub struct AppPackage {
    pub version: String,
    /// Worked out from the version.
    #[serde(skip)]
    pub code: i64,
    pub size: u64,
    pub sha256: String,
    pub certificate: String,
    pub whats_new: Vec<String>,
    #[serde(skip)]
    pub path: PathBuf,
}

/// The app on offer, if there is a good one. Read once, when the server starts.
#[derive(Debug, Clone, Default)]
pub struct OfferedApp(Option<AppPackage>);

impl OfferedApp {
    /// A server without its app still runs the shop, so a bad one is told in the log only.
    pub fn at(dir: &Path) -> Self {
        if !dir.join(DESCRIPTION).exists() {
            tracing::info!(dir = %dir.display(), "no app to offer to the devices");
            return Self(None);
        }
        match AppPackage::read(dir) {
            Ok(app) => {
                tracing::info!(version = app.version, "the app for the devices");
                Self(Some(app))
            }
            Err(reason) => {
                tracing::error!(dir = %dir.display(), reason, "the app is not offered");
                Self(None)
            }
        }
    }

    pub fn get(&self) -> Option<&AppPackage> {
        self.0.as_ref()
    }

    pub fn version(&self, version: &str) -> Option<&AppPackage> {
        self.get().filter(|app| app.version == version)
    }
}

impl AppPackage {
    pub fn read(dir: &Path) -> Result<Self, String> {
        let text = std::fs::read(dir.join(DESCRIPTION)).map_err(|e| e.to_string())?;
        let mut app: Self = serde_json::from_slice(&text).map_err(|e| e.to_string())?;
        app.code = app_version::code_of(&app.version).ok_or("the version is not a version")?;
        app.path = std::path::absolute(dir.join(FILE)).map_err(|e| e.to_string())?;
        app.check()?;
        Ok(app)
    }

    fn check(&self) -> Result<(), String> {
        let size = std::fs::metadata(&self.path).map_err(|e| format!("{FILE}: {e}"))?;
        let rules = [
            (size.len() == self.size, "the file has another size"),
            (is_digest(&self.sha256), "sha256 is not a digest"),
            (is_digest(&self.certificate), "certificate is not a digest"),
            (
                (1..=5).contains(&self.whats_new.len())
                    && self.whats_new.iter().all(|line| is_line(line)),
                "whats_new is not 1 to 5 lines of 1 to 120 characters",
            ),
        ];
        match rules.iter().find(|(holds, _)| !holds) {
            Some((_, reason)) => Err((*reason).to_owned()),
            None => Ok(()),
        }
    }
}

fn is_digest(text: &str) -> bool {
    text.len() == 64 && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn is_line(text: &str) -> bool {
    (1..=120).contains(&text.trim().chars().count()) && !text.contains('\n')
}
