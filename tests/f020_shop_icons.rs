//! The shop's own icon on the settings page (020 US1): given, changed, removed and put on a
//! background with the other settings, in one entry of the change history.

use crate::f003_common;
use crate::f020_owner;
use crate::leaks;

use std::path::PathBuf;

use app::models::{Shop, ShopIcon};
use app::services::AuditGate;
use f003_common::{Pos, count, pos};
use f020_owner::{BLUE, RED, icon, icon_of, png, remove_icon, save, save_icon, svg, url};
use futures::TryStreamExt;
use laravel::db;
use laravel::http::client::Attachment;
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const FULL: &str =
    "The picture could not be kept: the server's disk is full. The icon is as it was.";
const TOO_HEAVY: &str = "This picture is over 10 MB. Export a smaller one.";

/// Who, what and when of the newest entry of the change history, as the System page has it.
async fn newest(app: &Application, p: &Pos) -> (String, String, i64) {
    let page = app
        .get("/system")
        .acting_as(&p.owner)
        .await
        .assert_inertia();
    let row = page.prop("history.0").expect("an entry").clone();
    let text = |key: &str| row[key].as_str().unwrap().to_owned();
    (text("who"), text("what"), row["ts_ms"].as_i64().unwrap())
}

#[laravel::test]
async fn f020_as1_1_the_settings_say_how_large_a_picture_may_be(app: Application) {
    let p = pos().await;
    app.get(p.path("/settings"))
        .acting_as(&p.owner)
        .await
        .assert_inertia()
        .equals(
            "icon_limit",
            json!({ "bytes": 10 * 1024 * 1024, "message": TOO_HEAVY }),
        );
    assert_eq!(icon(&app, &p).await, Value::Null, "a new shop has none");
}

#[laravel::test]
async fn f020_as1_3_a_saved_icon_is_on_every_page(app: Application) {
    let p = pos().await;
    save_icon(&app, &p, png(RED), &[])
        .await
        .missing("errors.icon")
        .flash("success", "Settings saved.");
    let saved = icon(&app, &p).await;
    app.get(url(&saved))
        .await
        .assert_ok()
        .assert_header("content-type", "image/webp");
    assert_eq!(icon_of(&app, &p, &p.other_shop).await, Value::Null);
}

#[laravel::test]
async fn f020_as1_4_another_picture_has_another_address(app: Application) {
    let p = pos().await;
    save_icon(&app, &p, png(RED), &[]).await;
    let old = icon(&app, &p).await;
    save_icon(&app, &p, svg(BLUE), &[]).await;
    let new = icon(&app, &p).await;
    assert_ne!(url(&old), url(&new));
    app.get(url(&old)).await.assert_not_found();
    app.get(url(&new)).await.assert_ok();
    assert_eq!(count("shop_icons").await, 1);
}

#[laravel::test]
async fn f020_as1_5_a_removal_leaves_the_pages_as_before(app: Application) {
    let p = pos().await;
    save_icon(&app, &p, png(RED), &[]).await;
    let gone = icon(&app, &p).await;
    remove_icon(&app, &p)
        .await
        .flash("success", "Settings saved.");
    assert_eq!(icon(&app, &p).await, Value::Null);
    app.get(url(&gone)).await.assert_not_found();
    assert_eq!(count("shop_icons").await, 0);
}

#[laravel::test]
async fn f020_as1_7_a_refused_picture_changes_nothing(app: Application) {
    let p = pos().await;
    save_icon(&app, &p, png(RED), &[("icon_background", "black")]).await;
    let before = icon(&app, &p).await;
    let entries = count("audit_log").await;

    let refused = [
        (
            b"not a picture".to_vec(),
            "This kind of file cannot be used. Choose an SVG, PNG, JPEG, WebP or AVIF.",
        ),
        (
            png(BLUE)[..40].to_vec(),
            "This picture cannot be read. Try another file.",
        ),
        (vec![0; 10 * 1024 * 1024 + 1], TOO_HEAVY),
    ];
    for (picture, words) in refused {
        let changes = [("name", "Another name"), ("icon_background", "white")];
        save_icon(&app, &p, picture, &changes)
            .await
            .equals("errors.icon", words)
            .equals("currentShop.name", &p.shop.name)
            .missing_flash("success");
    }
    assert_eq!(icon(&app, &p).await, before);
    assert_eq!(count("audit_log").await, entries);
}

#[laravel::test]
async fn f020_as1_8_the_history_says_what_was_done_to_the_icon(app: Application) {
    let p = pos().await;
    let begun = app::support::now_ms();
    save_icon(&app, &p, png(RED), &[]).await;
    let (who, what, when) = newest(&app, &p).await;
    assert_eq!(who, "owner");
    assert!((begun..=app::support::now_ms()).contains(&when), "{when}");
    assert!(what.contains("icon added"), "{what}");
    assert!(!what.contains("background"), "{what}");

    save_icon(&app, &p, svg(BLUE), &[("icon_background", "black")]).await;
    let what = newest(&app, &p).await.1;
    assert!(
        what.contains("icon changed; icon background Black"),
        "{what}"
    );

    save(&app, &p, &[("icon_background", "transparent")]).await;
    let what = newest(&app, &p).await.1;
    assert!(what.contains("icon background Transparent"), "{what}");
    assert!(!what.contains("icon changed"), "{what}");

    let entries = count("audit_log").await;
    save_icon(&app, &p, svg(BLUE), &[("icon_background", "transparent")]).await;
    assert_eq!(count("audit_log").await, entries + 1, "the settings");
    let what = newest(&app, &p).await.1;
    assert!(!what.contains("icon"), "the same picture again: {what}");

    remove_icon(&app, &p).await;
    let (who, what, _) = newest(&app, &p).await;
    assert_eq!(who, "owner");
    assert!(what.contains("icon removed"), "{what}");
    assert!(!what.contains("background"), "{what}");
}

#[laravel::test]
async fn f020_as1_10_the_background_is_white_at_first_and_stays(app: Application) {
    let p = pos().await;
    save(&app, &p, &[("icon_background", "black")]).await;
    assert_eq!(icon(&app, &p).await, Value::Null, "nothing to put on it");

    save_icon(&app, &p, png(RED), &[]).await;
    assert_eq!(icon(&app, &p).await["background"], "white");
    let address = icon(&app, &p).await["url"].clone();
    save(&app, &p, &[("icon_background", "black")]).await;
    assert_eq!(
        icon(&app, &p).await,
        json!({ "url": address, "background": "black" })
    );

    save_icon(&app, &p, png(BLUE), &[]).await;
    assert_eq!(icon(&app, &p).await["background"], "black");
    remove_icon(&app, &p).await;
    save_icon(&app, &p, png(BLUE), &[]).await;
    assert_eq!(icon(&app, &p).await["background"], "white", "forgotten");

    save(&app, &p, &[("icon_background", "green")])
        .await
        .has("errors.icon_background");
}

#[laravel::test]
async fn f020_only_the_owner_gives_a_shop_its_icon(app: Application) {
    let p = pos().await;
    let sent = || {
        app.patch(p.path(""))
            .form([
                ("name", "Taken over"),
                ("time_zone", "Asia/Manila"),
                ("gap_threshold_s", "10"),
            ])
            .attach("icon", Attachment::from_data(png(RED), "logo.png"))
    };
    sent().await.assert_redirect_to("/login");
    sent().acting_as(&p.ana).await.assert_forbidden();
    assert_eq!(count("shop_icons").await, 0);
}

#[laravel::test]
async fn f020_no_icon_is_saved_while_the_history_check_fails(app: Application) {
    let p = pos().await;
    app.swap(AuditGate::new(false));
    save_icon(&app, &p, png(RED), &[])
        .await
        .equals("errors._code", "audit_broken");
    assert_eq!(count("shop_icons").await, 0);
}

/// The database cannot grow by a page, as on a disk without room.
#[laravel::test]
async fn f020_on_a_full_disk_the_icon_stays_as_it_was(app: Application) {
    let p = pos().await;
    save_icon(&app, &p, svg(RED), &[]).await;
    let before = icon(&app, &p).await;
    let entries = count("audit_log").await;
    // A comment makes the drawing as heavy as one may be, more than the free pages hold.
    let mut heavy = svg(BLUE);
    heavy.extend_from_slice(format!("<!--{}-->", "x".repeat(190_000)).as_bytes());

    let pages = db::query!("PRAGMA page_count").scalar::<i64>().await;
    limit_pages(pages.unwrap().unwrap()).await;
    save_icon(&app, &p, heavy, &[("name", "Another name")])
        .await
        .equals("errors.icon", FULL)
        .equals("currentShop.name", &p.shop.name);
    limit_pages(1_073_741_823).await;

    assert_eq!(icon(&app, &p).await, before);
    assert_eq!(count("audit_log").await, entries);
}

async fn limit_pages(pages: i64) {
    db::default_connection()
        .unwrap()
        .query(db::sqlx::AssertSqlSafe(format!(
            "PRAGMA max_page_count = {pages}"
        )))
        .scalar::<i64>()
        .await
        .unwrap();
}

#[laravel::test]
async fn f020_of_two_saves_the_last_one_counts(app: Application) {
    let p = pos().await;
    let (red, blue) = tokio::join!(
        save_icon(&app, &p, svg(RED), &[]),
        save_icon(&app, &p, svg(BLUE), &[])
    );
    red.missing("errors.icon");
    blue.missing("errors.icon");
    save_icon(&app, &p, svg(RED), &[]).await;
    let kept = ShopIcon::query().get().await.unwrap();
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].picture, svg(RED));
}

#[laravel::test]
async fn f020_the_json_api_leaves_the_icon_alone(app: Application) {
    let p = pos().await;
    save_icon(&app, &p, png(RED), &[("icon_background", "black")]).await;
    let before = icon(&app, &p).await;
    let r = app
        .patch(format!("/api/shops/{}", p.shop.id))
        .acting_as(&p.owner)
        .json(json!({ "gap_threshold_s": 20, "icon_removed": true, "icon_background": "white" }))
        .await;
    r.assert_ok().assert_json_missing_path("icon");
    assert_eq!(icon(&app, &p).await, before);
    let what = newest(&app, &p).await.1;
    assert!(!what.contains("icon"), "{what}");
}

#[laravel::test]
async fn f020_as2_4_the_uploaded_file_is_not_kept(app: Application) {
    const SECRET: &[u8] = b"taken at home by Liza";
    let receipts = storage::fake("receipts").unwrap();
    let p = pos().await;
    // What stands after the end of a PNG is no part of its picture.
    let mut upload = png(RED);
    upload.extend_from_slice(SECRET);
    save_icon(&app, &p, upload.clone(), &[]).await;

    let dump = leaks::sql_dump_hex().await;
    for bytes in [&upload[..], SECRET, b"logo.png"] {
        assert!(!dump.contains(&hex(bytes)), "in the database");
    }
    let files: Vec<String> = receipts.all_files("").try_collect().await.unwrap();
    assert!(files.is_empty(), "{files:?}");
    let left: Vec<PathBuf> = std::fs::read_dir(std::env::temp_dir())
        .unwrap()
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|path| path.is_file())
        .filter(|path| std::fs::read(path).is_ok_and(|bytes| bytes == upload))
        .collect();
    assert!(left.is_empty(), "{left:?}");

    let kept = ShopIcon::query().first().await.unwrap().unwrap();
    let address = icon(&app, &p).await;
    let shown = app.get(url(&address)).await;
    shown.assert_header("content-type", "image/webp");
    assert_eq!(shown.text(), String::from_utf8_lossy(&kept.picture));
    let made = image::load_from_memory(&kept.picture).unwrap().to_rgb8();
    assert_eq!(made.dimensions(), (64, 64));

    save_icon(&app, &p, svg(BLUE), &[]).await;
    let address = icon(&app, &p).await;
    let shown = app.get(url(&address)).await;
    shown.assert_header("content-type", "image/svg+xml");
    assert_eq!(shown.text().into_bytes(), svg(BLUE), "as it was");
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02X}")).collect()
}

/// A shop opened after others have their icons has none.
#[laravel::test]
async fn f020_a_new_shop_has_no_icon(app: Application) {
    let p = pos().await;
    save_icon(&app, &p, png(RED), &[]).await;
    app.post("/shops")
        .acting_as(&p.owner)
        .form([("name", "Second branch"), ("time_zone", "Asia/Manila")])
        .await
        .assert_redirect();
    let new = Shop::query()
        .filter(Shop::name.eq("Second branch"))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(icon_of(&app, &p, &new).await, Value::Null);
}
