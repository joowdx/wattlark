//! Shop actions (001 FR-001): unique names, audit of only what changed.

use crate::common;

use app::actions::shops::{self, NewShop, ShopChanges};
use common::{data, kit, last_audit_of, refused};
use laravel::testing::prelude::*;

#[laravel::test]
async fn f001_fr001_shops_are_opened_and_changed(_app: Application) {
    let k = kit().await;
    let new = || NewShop {
        name: "Main St".into(),
        time_zone: "Asia/Manila".into(),
    };
    let shop = shops::create(k.owner, new(), k.now()).await.unwrap();
    assert_eq!(
        data(&last_audit_of("shop").await),
        serde_json::json!({ "name": "Main St", "time_zone": "Asia/Manila" })
    );
    assert_eq!(
        refused(shops::create(k.owner, new(), k.now()).await),
        (409, "name_taken")
    );

    let change = ShopChanges {
        gap_threshold_s: Some(30),
        ..Default::default()
    };
    let shop = shops::update(k.owner, shop, change, &k.recorder)
        .await
        .unwrap();
    assert_eq!((shop.name.as_str(), shop.gap_threshold_s), ("Main St", 30));
    assert_eq!(
        data(&last_audit_of("shop").await),
        serde_json::json!({ "gap_threshold_s": 30 })
    );
}
