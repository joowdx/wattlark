//! 022 AS1-1 and SC-001: what measures is called a meter in every text. "Plug" is only a kind of
//! meter, or what somebody did to its power.

use std::fs;
use std::path::{Path, PathBuf};

/// Where the word may stay (contracts/owner-web.md "Words elsewhere").
const ALLOWED: [&str; 4] = ["smart plug", "unplugged", "plus plug s", "plug s"];

/// The icon of a meter in the library, in its lines of code.
const ICON: [&str; 3] = ["import {", "<Plug className", "? PlugIcon"];

/// The names that the makers gave their models, the code of a kind of meter, which the pages turn
/// into "Smart plug", the old interface until T036, and the names in a shop filled before 022.
const OTHER: [&str; 6] = [
    "src/support/shelly/models.rs",
    "src/support/fake/models.rs",
    "src/services/meter_driver.rs",
    "src/services/plug_driver.rs",
    "src/services/network_scanner.rs",
    "src/actions/rebuild/old_names.rs",
];

#[test]
fn f022_as1_1_the_site_and_the_app_say_meter() {
    let site = files("resources/js", &["ts", "tsx"]);
    let pictures = files("resources/pictures", &["json", "svg"]);
    let app = files("android/app/src/main", &["kt", "xml"]);
    assert!(!site.is_empty() && !pictures.is_empty() && !app.is_empty());
    let found: Vec<String> = [site, pictures, app]
        .iter()
        .flatten()
        .flat_map(|file| lines_with_plug(file, &read(file)))
        .collect();
    assert_eq!(found, Vec::<String>::new());
}

#[test]
fn f022_sc001_no_message_of_the_server_says_plug() {
    let found: Vec<String> = files("src", &["rs"])
        .iter()
        .filter(|file| !OTHER.iter().any(|other| file.ends_with(other)))
        .flat_map(|file| lines_with_plug(file, &texts(&read(file))))
        .collect();
    assert_eq!(found, Vec::<String>::new());
}

#[test]
fn f022_sc001_the_check_finds_the_word_in_a_text_and_not_in_code() {
    let code = "// plug\nlet plug = '\"';\nsay(\"Plug \\\" offline\");\nsay(\"Smart plug\");";
    let found = lines_with_plug(Path::new("a.rs"), &texts(code));
    assert_eq!(found, ["a.rs: Plug \\\" offline"]);
}

fn files(folder: &str, kinds: &[&str]) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut folders = vec![Path::new(env!("CARGO_MANIFEST_DIR")).join(folder)];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            let kind = path.extension().and_then(|e| e.to_str()).unwrap_or("");
            if path.is_dir() {
                folders.push(path);
            } else if kinds.contains(&kind) {
                found.push(path);
            }
        }
    }
    found.sort();
    found
}

fn read(file: &Path) -> String {
    fs::read_to_string(file).unwrap()
}

fn lines_with_plug(file: &Path, text: &str) -> Vec<String> {
    let says_plug = |line: &&str| {
        let mut line = line.to_lowercase();
        for allowed in ALLOWED {
            line = line.replace(allowed, "");
        }
        line.contains("plug")
    };
    let name = file
        .strip_prefix(env!("CARGO_MANIFEST_DIR"))
        .unwrap_or(file);
    text.lines()
        .filter(says_plug)
        .filter(|line| !ICON.iter().any(|code| line.trim_start().starts_with(code)))
        .map(|line| format!("{}: {}", name.display(), line.trim()))
        .collect()
}

/// The texts between quotes in Rust code, one on each line.
fn texts(code: &str) -> String {
    let mut found = String::new();
    let mut inside = false;
    let code: String = code
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .map(|line| line.replace("'\"'", "' '") + "\n")
        .collect();
    let mut chars = code.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                inside = !inside;
                found.push('\n');
            }
            '\\' if inside => {
                found.push(c);
                found.extend(chars.next());
            }
            _ if inside => found.push(c),
            _ => {}
        }
    }
    found
}
