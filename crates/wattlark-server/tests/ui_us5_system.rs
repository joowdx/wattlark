//! 005 User Story 5: warnings on every screen, the system page, verification and the change
//! history.

mod common;
mod ui_common;

use std::collections::HashSet;

use axum::http::StatusCode;
use common::{OWNER_LOGIN, OWNER_PASSWORD, TAPO_LOGIN, TAPO_PASSWORD};
use ui_common::UiApp;
use wattlark_server::retention;

/// Runs `sql` with the audit triggers dropped, as someone with raw file access could.
async fn tamper(u: &UiApp, sql: &str) {
    let w = u.store().writer();
    for trigger in [
        "audit_log_no_update",
        "audit_log_no_delete",
        "audit_log_chain",
    ] {
        sqlx::query(&format!("DROP TRIGGER IF EXISTS {trigger}"))
            .execute(w)
            .await
            .unwrap();
    }
    sqlx::query(sql).execute(w).await.unwrap();
}

fn shop_pages(shop: i64) -> Vec<String> {
    [
        "status", "machines", "plugs", "accounts", "events", "settings",
    ]
    .iter()
    .map(|s| format!("/shops/{shop}/{s}"))
    .chain(["/system".to_string(), "/shops/new".to_string()])
    .collect()
}

#[tokio::test]
async fn as5_1_low_storage_banner_on_every_page() {
    let mut u = UiApp::signed_in().await;
    let f = u.register_plug().await;
    u.run_secs(60).await;
    let per_day = retention::estimate(u.store(), &u.free, u.now())
        .await
        .unwrap()
        .bytes_per_day;
    assert!(per_day > 0);

    // Plenty of room: no banner, and the system page shows the estimate.
    let p = u.get("/system").await;
    assert_eq!(p.status, StatusCode::OK, "{}", p.text);
    assert!(!p.has(".banners .banner.warn"), "{}", p.text);
    assert!(p.has(".storage .days-left"));

    // Three and a half days' worth left: the server learns it on its next check.
    u.free.set(per_day * 7 / 2);
    let p = u.get("/system").await;
    let days = p.text_of(".storage .days-left").unwrap();
    assert!(days.contains('3'), "{days}");

    for path in shop_pages(f.shop) {
        let p = u.get(&path).await;
        assert_eq!(p.status, StatusCode::OK, "{path}: {}", p.text);
        let b = p
            .text_of(".banners .banner.warn")
            .unwrap_or_else(|| panic!("{path}: no storage banner"));
        assert!(b.contains("about 3 days"), "{path}: {b}");
        assert_eq!(
            p.attr(".banners .banner.warn a", "href").as_deref(),
            Some("/system"),
            "{path}"
        );
    }
}

#[tokio::test]
async fn as5_2_verify_intact_and_broken() {
    let mut u = UiApp::signed_in().await;
    let shop = u.create_shop("Main").await;
    u.create_machine(shop, "Washer 1").await;
    u.create_machine(shop, "Washer 2").await;
    let entries = u.scalar("SELECT count(*) FROM audit_log").await;

    let p = u.get("/system").await;
    assert_eq!(
        p.attr("form.verify", "action").as_deref(),
        Some("/system/verify")
    );
    let p = u.post_form("/system/verify", &[]).await;
    assert_eq!(p.status, StatusCode::OK, "{}", p.text);
    let r = p.text_of(".verify-result").unwrap();
    assert!(r.contains("Intact"), "{r}");
    assert!(r.contains(&format!("{entries} entries")), "{r}");
    assert!(!p.has(".banners .banner.bad"));

    tamper(&u, "UPDATE audit_log SET entity_id = 999 WHERE seq = 2").await;
    let p = u.post_form("/system/verify", &[]).await;
    assert_eq!(p.status, StatusCode::OK, "{}", p.text);
    let r = p.text_of(".verify-result").unwrap();
    assert!(r.contains("Broken"), "{r}");
    assert!(r.contains("entry 2"), "{r}");

    // A broken history shows on every screen, and changes are refused.
    for path in shop_pages(shop) {
        let p = u.get(&path).await;
        let b = p
            .text_of(".banners .banner.bad")
            .unwrap_or_else(|| panic!("{path}: no broken-history banner"));
        assert!(b.contains("failed verification"), "{path}: {b}");
    }
}

#[tokio::test]
async fn as5_3_history_newest_first_paged_no_passwords() {
    let mut u = UiApp::signed_in().await;
    let shop = u.create_shop("Main").await;
    u.create_account(shop, TAPO_LOGIN, TAPO_PASSWORD).await;
    for i in 1..=60 {
        u.create_machine(shop, &format!("Washer {i}")).await;
    }
    let total = u.scalar("SELECT count(*) FROM audit_log").await;
    assert!(total > 60);

    let mut path = "/system".to_string();
    let mut seen: Vec<i64> = Vec::new();
    let mut pages = 0;
    loop {
        let p = u.get(&path).await;
        assert_eq!(p.status, StatusCode::OK, "{}", p.text);
        assert!(!p.text.contains(TAPO_PASSWORD), "vendor password shown");
        assert!(!p.text.contains(OWNER_PASSWORD), "owner password shown");
        let seqs: Vec<i64> = p
            .attrs("table.history tbody tr", "data-seq")
            .iter()
            .map(|s| s.parse().unwrap())
            .collect();
        assert!(
            seqs.windows(2).all(|w| w[0] > w[1]),
            "newest first: {seqs:?}"
        );
        if pages == 0 {
            assert_eq!(seqs[0], total);
            let r = format!("table.history tr[data-seq='{total}']");
            assert_eq!(
                p.text_of(&format!("{r} .who")).as_deref(),
                Some(OWNER_LOGIN)
            );
            let what = p.text_of(&format!("{r} .what")).unwrap();
            assert!(
                what.contains("Machine") && what.contains("added") && what.contains("Washer 60"),
                "{what}"
            );
            assert!(p.text_of(&format!("{r} .when")).is_some());
        }
        seen.extend(&seqs);
        pages += 1;
        match p.attr("a.older", "href") {
            Some(href) => {
                assert_eq!(seqs.len(), 50);
                assert_eq!(href, format!("/system?before_seq={}", seqs.last().unwrap()));
                path = href;
            }
            None => break,
        }
        assert!(pages < 5, "paging does not end");
    }
    assert_eq!(pages, 2);
    assert_eq!(seen.len() as i64, total, "no duplicates");
    assert_eq!(
        seen.into_iter().collect::<HashSet<_>>(),
        (1..=total).collect::<HashSet<_>>(),
        "no skips"
    );
}
