//! 031 FR-019: `build/app-package.sh` lets only the right app into a release. The tools of Android are
//! played by two scripts, so this runs where there is no Android SDK.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use app::services::OfferedApp;
use tempfile::TempDir;

const KEY: &str = "7454ab488d12b0cd709dee70fad70b471583e15c9be534d33d6dacda6954b8ba";

/// A project with one app that is good until a test changes something.
struct Project {
    dir: TempDir,
    package: &'static str,
    version: &'static str,
    code: &'static str,
    debuggable: bool,
    key: &'static str,
    part: &'static str,
    words: String,
}

impl Project {
    fn good() -> Self {
        Self {
            dir: TempDir::new().unwrap(),
            package: "app.wattlark.attendant",
            version: "0.4.0",
            code: "400",
            debuggable: false,
            key: KEY,
            part: "lib/arm64-v8a/libx.so",
            words: "The app updates with a button.\n\nSell is quicker.\n".into(),
        }
    }

    fn path(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }

    fn write(&self, name: &str, text: &str) {
        let path = self.path(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, text).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    }

    fn make(&self) {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let script = fs::read_to_string(root.join("build/app-package.sh")).unwrap();
        self.write("build/app-package.sh", &script);
        self.write("Cargo.toml", "[package]\nversion = \"0.4.0\"\n");
        self.write("android/signing-certificate.sha256", &format!("{KEY}\n"));
        self.write("android/whats-new/0.4.0.txt", &self.words);
        let debuggable = if self.debuggable {
            "\napplication-debuggable"
        } else {
            ""
        };
        self.write(
            "tools/aapt2",
            &format!(
                "#!/bin/sh\ncat <<'X'\npackage: name='{}' versionCode='{}' versionName='{}' \
                 platformBuildVersionName='17'{debuggable}\nX\n",
                self.package, self.code, self.version
            ),
        );
        self.write(
            "tools/apksigner",
            &format!(
                "#!/bin/sh\necho 'Signer #1 certificate DN: CN=x'\n\
                 echo 'Signer #1 certificate SHA-256 digest: {}'\n",
                self.key
            ),
        );
        let zip =
            "import sys, zipfile\nzipfile.ZipFile(sys.argv[1], 'w').writestr(sys.argv[2], 'x')";
        let made = Command::new("python3")
            .args(["-c", zip])
            .arg(self.path("a.apk"))
            .arg(self.part)
            .status();
        assert!(made.unwrap().success());
    }

    fn run(&self, last: &str) -> Output {
        Command::new("bash")
            .arg(self.path("build/app-package.sh"))
            .arg(self.path("a.apk"))
            .arg(last)
            .env("ANDROID_BUILD_TOOLS", self.path("tools"))
            .env_remove("WATTLARK_APP_OUT")
            .output()
            .unwrap()
    }

    /// Why it stopped; nothing is left for a release then.
    fn refused(&self, last: &str) -> String {
        let output = self.run(last);
        assert!(!output.status.success());
        assert!(!self.path("build/app/app.json").exists());
        String::from_utf8(output.stderr).unwrap()
    }
}

/// Makes one thing wrong.
type Change = fn(&mut Project);

#[test]
fn f031_fr019_a_good_app_is_what_the_server_offers() {
    let project = Project::good();
    project.make();
    let output = project.run("0.3.0");
    assert!(output.status.success(), "{output:?}");

    let offered = OfferedApp::at(&project.path("build/app"));
    let app = offered
        .get()
        .expect("the server takes what the script made");
    assert_eq!((app.version.as_str(), app.code), ("0.4.0", 400));
    assert_eq!(app.certificate, KEY);
    assert_eq!(
        app.whats_new,
        ["The app updates with a button.", "Sell is quicker."]
    );
    assert_eq!(
        fs::read(&app.path).unwrap(),
        fs::read(project.path("a.apk")).unwrap()
    );
    let digest = <sha2::Sha256 as sha2::Digest>::digest(fs::read(&app.path).unwrap());
    assert_eq!(app.sha256, hex::encode(digest));
}

#[test]
fn f031_fr019_a_wrong_app_stops_the_release() {
    let wrong: [(Change, &str); 9] = [
        (|p| p.package = "app.other", "not the attendant app"),
        (|p| p.version = "0.3.9", "Cargo.toml says"),
        (|p| p.code = "14", "the code is"),
        (|p| p.debuggable = true, "debug build"),
        (|p| p.key = "00", "another key"),
        (|p| p.part = "lib/x86_64/libx.so", "x86"),
        (|p| p.words = "\n".into(), "1 to 5 lines"),
        (|p| p.words = "a\n".repeat(6), "1 to 5 lines"),
        (|p| p.words = "a".repeat(121), "at most 120"),
    ];
    for (change, reason) in wrong {
        let mut project = Project::good();
        change(&mut project);
        project.make();
        let said = project.refused("");
        assert!(said.contains(reason), "{reason}: {said}");
    }
}

#[test]
fn f031_fr019_an_app_that_is_not_newer_or_has_no_words_stops_the_release() {
    let project = Project::good();
    project.make();
    assert!(project.refused("0.4.0").contains("not newer"));
    assert!(project.refused("1.0.0").contains("not newer"));
    fs::remove_file(project.path("android/whats-new/0.4.0.txt")).unwrap();
    assert!(project.refused("").contains("is missing"));
}

#[test]
fn f031_fr019_an_app_over_200_mb_stops_the_release() {
    let project = Project::good();
    project.make();
    let file = fs::File::options()
        .write(true)
        .open(project.path("a.apk"))
        .unwrap();
    file.set_len(200 * 1024 * 1024 + 1).unwrap();
    assert!(project.refused("").contains("over 200 MB"));
}
