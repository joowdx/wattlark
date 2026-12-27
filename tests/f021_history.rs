//! 021 FR-016: which photos a sale has, and why one is missing, is in the change history, and a photo
//! changed, taken away or added past the app is found (constitution V).

use crate::f021_common;

use app::models::{AuditEntry, ChainStatus, ServicePhoto};
use f021_common::f018::f014::f010::f003::ledger::{audit_catalogue, audit_stock, run};
use f021_common::f018::f014::f010::f003::{last_entry, last_sale};
use f021_common::f018::f014::*;
use f021_common::photos::light_photo;
use f021_common::shoes::shoes;
use f021_common::{fingerprint, with_photos};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

async fn verdict() -> ChainStatus {
    app::services::AuditGate::new(true).verify().await.unwrap()
}

async fn intact() {
    let now = verdict().await;
    assert!(matches!(now, ChainStatus::Intact { .. }), "{now:?}");
}

/// One Shoe cleaning with a photo, one whose camera did not work, and a package with a photo of its
/// Shoe cleaning, sold to Ana Cruz.
async fn sold(app: &Application) -> [Vec<u8>; 2] {
    let f = shoes(app).await;
    audit_catalogue(&f.kit.pos.owner, &f.kit.pos.shop).await;
    audit_stock(&f.kit.pos.owner, &f.kit.pos.shop).await;
    let photos = [light_photo(20, 20), light_photo(24, 20)];
    let with = with_photos(f.shoes("required", "no"), &[(&photos[0], 2_000)]);
    let mut without = f.shoes("required", "no");
    without["no_photo"] = json!("camera");
    let mut pair = f.pair("required", "no");
    pair["parts"][0] = with_photos(pair["parts"][0].clone(), &[(&photos[1], 1_000)]);
    let sale = f.sale(2, &[with, without, pair], Some("Ana Cruz"));
    assert_eq!(outcomes(app, &[sale]).await, ["stored"]);
    intact().await;
    photos
}

async fn entry() -> Value {
    let entry = AuditEntry::query()
        .filter(AuditEntry::entity.eq("sale"))
        .filter(AuditEntry::action.eq("record"));
    let entry = entry.first_or_fail().await.unwrap();
    serde_json::from_str(&entry.data).unwrap()
}

#[laravel::test]
async fn f021_fr016_the_history_says_which_photos_a_sale_has(app: Application) {
    let photos = sold(&app).await;
    let (data, at) = (entry().await, last_sale().await.ts_ms);
    let named = |photo: &[u8], before: i64| json!([{ "piece": 1, "position": 1, "sha256": fingerprint(photo), "taken_ms": at - before }]);
    let lines = &data["lines"];
    assert_eq!(lines[0]["photos"], named(&photos[0], 2_000));
    assert_eq!(lines[1]["photos"], json!([]));
    assert_eq!(lines[1]["no_photo"], "camera");
    assert_eq!(lines[2]["parts"][0]["photos"], named(&photos[1], 1_000));
    assert_eq!(lines[2]["parts"][0]["asks_photo"], "required");
    assert_eq!(lines[0]["asks_photo"], "required");
    assert!(!data.to_string().contains("Cruz"), "{data}");
}

#[laravel::test]
async fn f021_fr016_a_photo_that_was_changed_is_found(app: Application) {
    sold(&app).await;
    let first_bad_id = last_entry(last_sale().await.id).await.id;
    run("DROP TRIGGER service_photos_no_update").await.unwrap();
    let photos = ServicePhoto::of_sales([last_sale().await.id])
        .await
        .unwrap();
    assert_eq!(photos.len(), 2);
    for photo in photos {
        let set =
            |set: String| format!("UPDATE service_photos SET {set} WHERE id = '{}'", photo.id);
        let changes = [
            (
                "sha256 = replace(sha256, substr(sha256, 1, 1), 'g')".to_owned(),
                "sha256",
                format!("'{}'", photo.sha256),
            ),
            (
                format!("taken_ms = {}", photo.taken_ms - 1),
                "taken_ms",
                photo.taken_ms.to_string(),
            ),
            ("position = 2".to_owned(), "position", "1".to_owned()),
        ];
        for (change, column, before) in changes {
            assert_eq!(run(&set(change)).await.unwrap(), 1);
            let found = verdict().await;
            let (entity, id) = ("service_photos", photo.id);
            let expected = if column == "position" {
                ChainStatus::Unrecorded { entity, id }
            } else {
                ChainStatus::Broken { first_bad_id }
            };
            assert_eq!(found, expected, "{column}");
            run(&set(format!("{column} = {before}"))).await.unwrap();
            intact().await;
        }
    }
}

#[laravel::test]
async fn f021_fr016_a_photo_that_was_added_or_taken_away_is_found(app: Application) {
    sold(&app).await;
    let first_bad_id = last_entry(last_sale().await.id).await.id;
    let id = laravel::str::uuid7();
    let added = format!(
        "INSERT INTO service_photos (id, shop_id, sale_id, sale_line_id, sale_part_id, piece,
             position, sha256, taken_ms)
         SELECT '{id}', shop_id, sale_id, sale_line_id, sale_part_id, piece, 2, '{}', taken_ms
         FROM service_photos LIMIT 1",
        "a".repeat(64)
    );
    assert_eq!(run(&added).await.unwrap(), 1);
    let entity = "service_photos";
    assert_eq!(verdict().await, ChainStatus::Unrecorded { entity, id });

    run("DROP TRIGGER service_photos_no_delete").await.unwrap();
    let gone = format!("DELETE FROM service_photos WHERE id = '{id}'");
    run(&gone).await.unwrap();
    intact().await;
    run("DELETE FROM service_photos WHERE sale_part_id IS NULL")
        .await
        .unwrap();
    assert_eq!(verdict().await, ChainStatus::Broken { first_bad_id });
}

#[laravel::test]
async fn f021_fr016_a_reason_or_a_mark_that_was_changed_is_found(app: Application) {
    sold(&app).await;
    let first_bad_id = last_entry(last_sale().await.id).await.id;
    for table in ["sale_lines", "sale_line_parts"] {
        run(&format!("DROP TRIGGER {table}_no_update"))
            .await
            .unwrap();
    }
    for (change, back) in [
        (
            "sale_lines SET no_photo = 'space' WHERE line_no = 2",
            "sale_lines SET no_photo = 'camera' WHERE line_no = 2",
        ),
        (
            "sale_lines SET tracked = 1 WHERE line_no = 1",
            "sale_lines SET tracked = 0 WHERE line_no = 1",
        ),
        (
            "sale_line_parts SET tracked = 1 WHERE part_no = 1",
            "sale_line_parts SET tracked = 0 WHERE part_no = 1",
        ),
    ] {
        assert_eq!(run(&format!("UPDATE {change}")).await.unwrap(), 1);
        let found = verdict().await;
        assert_eq!(found, ChainStatus::Broken { first_bad_id }, "{change}");
        run(&format!("UPDATE {back}")).await.unwrap();
        intact().await;
    }
}
