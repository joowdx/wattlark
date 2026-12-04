//! Test-only fixture generator for the Laravel rewrite (spec 006, T009, research R16). Records a
//! small bench database with the Rust server on fake plugs, so no real login or password is
//! committed: readings, a closed gap, an open gap at shutdown, and the audit chain. Writes
//! `bench.db` and `bench.key` (a throwaway master key) into the directory given as argument.

#[path = "../tests/common/mod.rs"]
mod common;

use common::TestApp;

#[tokio::main]
async fn main() {
    let out = std::path::PathBuf::from(std::env::args().nth(1).expect("usage: bench_fixture <out dir>"));
    let t = TestApp::with_owner().await;
    let fx = t.register_plug().await;
    let _ = fx.machine;
    t.run_secs(60).await;
    // Unreachable for 20 s: a gap opens, then closes when readings resume.
    t.lan.set_reachable(false);
    t.run_secs(20).await;
    t.lan.set_reachable(true);
    t.run_secs(30).await;
    // Unreachable again and stopped: the gap is still open at shutdown (spec 006 edge case).
    t.lan.set_reachable(false);
    t.run_secs(15).await;

    let TestApp { dir, app, .. } = t;
    app.shutdown().await;
    std::fs::copy(dir.path().join("wattlark.db"), out.join("bench.db")).unwrap();
    std::fs::copy(dir.path().join("master.key"), out.join("bench.key")).unwrap();
}
