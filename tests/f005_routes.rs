//! `resources/js/lib/routes.ts` names every owner-screen route the server has, with the same
//! method and path (T034).

use std::collections::BTreeSet;
use std::process::Command;

/// No page builds this address: it comes whole in the props `icon.url` (020).
const TOLD_IN_PROPS: &str = "/shops/{shop}/icon/{version}";

fn camel(snake: &str) -> String {
    let mut out = String::new();
    let mut upper = false;
    for c in snake.chars() {
        if c == '_' {
            upper = true;
        } else if upper {
            out.extend(c.to_uppercase());
            upper = false;
        } else {
            out.push(c);
        }
    }
    out
}

/// `(group.name, method, path)` for every web route `route:list` reports.
fn server_routes() -> BTreeSet<(String, String, String)> {
    let out = Command::new(env!("CARGO_BIN_EXE_wattlark"))
        .args(["route:list", "--json"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("route:list runs");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let list: Vec<serde_json::Value> = serde_json::from_slice(&out.stdout).unwrap();
    let mut routes = BTreeSet::new();
    for r in list {
        let handler = r["handler"].as_str().unwrap_or_default();
        let Some(rest) = handler.strip_prefix("app::http::handlers::") else {
            continue;
        };
        let uri = r["uri"].as_str().unwrap();
        if rest.starts_with("api::") || uri.starts_with("/api/") || uri == TOLD_IN_PROPS {
            continue;
        }
        let (group, name) = rest.split_once("::").unwrap();
        let method = r["methods"]
            .as_array()
            .unwrap()
            .iter()
            .map(|m| m.as_str().unwrap().to_lowercase())
            .find(|m| m != "head")
            .unwrap();
        routes.insert((format!("{}.{name}", camel(group)), method, uri.to_owned()));
    }
    routes
}

fn client_routes() -> BTreeSet<(String, String, String)> {
    let text = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/js/lib/routes.ts"),
    )
    .unwrap()
    // A long one is wrapped over several lines.
    .replace("route(\n        '", "route('")
    .replace("',\n        '", "', '");
    let mut group = String::new();
    let mut routes = BTreeSet::new();
    for line in text.lines().map(str::trim) {
        if let Some(rest) = line.strip_prefix("export const ") {
            group = rest.split_whitespace().next().unwrap().to_owned();
        } else if let Some((name, rest)) = line.split_once(": route('") {
            let (method, rest) = rest.split_once("', '").unwrap();
            let path = rest.split_once('\'').unwrap().0;
            routes.insert((
                format!("{group}.{name}"),
                method.to_owned(),
                path.to_owned(),
            ));
        }
    }
    routes
}

#[test]
fn f005_routes_ts_matches_the_server() {
    let server = server_routes();
    let client = client_routes();
    assert!(!server.is_empty());
    let missing: Vec<_> = server.difference(&client).collect();
    let stale: Vec<_> = client.difference(&server).collect();
    assert!(
        missing.is_empty() && stale.is_empty(),
        "missing in routes.ts: {missing:?}\nnot on the server: {stale:?}"
    );
}

/// Each part of an address is one plain word, as the tabs are.
#[test]
fn f019_fr034_every_address_is_made_of_single_words() {
    let dashed: Vec<_> = server_routes()
        .into_iter()
        .map(|(_, _, path)| path)
        .filter(|path| path.contains('-'))
        .collect();
    assert!(dashed.is_empty(), "{dashed:?}");
}
