//! 031 FR-010, research R11: the server hears of a newer release, and nobody hears of the shop.

use crate::f010_common as common;

use app::services::releases;
use app::support::app_version::SERVER;
use common::kit;
use laravel::http::client;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde_json::json;

const LIST: &str = "api.github.com/*";

#[laravel::test]
async fn f031_fr010_a_newer_release_is_known(_app: Application) {
    let _http = client::fake().with(LIST, json!({ "tag_name": "v99.1.2" }));
    releases::look().await.unwrap();
    assert_eq!(releases::newer().await.unwrap().as_deref(), Some("99.1.2"));
}

#[laravel::test]
async fn f031_fr010_a_release_that_is_not_newer_is_no_news(app: Application) {
    for tag in [
        format!("v{SERVER}"),
        "v0.3.0".into(),
        "v99".into(),
        "99.0.0".into(),
    ] {
        let _http = client::fake().with(LIST, json!({ "tag_name": tag }));
        releases::look().await.unwrap();
        assert_eq!(releases::newer().await.unwrap(), None, "{tag}");
        app.travel(25.hours());
    }
}

#[laravel::test]
async fn f031_fr010_it_asks_once_a_day_and_says_nothing_of_the_shop(app: Application) {
    let kit = kit().await;
    let http = client::fake().with(LIST, json!({ "tag_name": "v99.0.0" }));
    releases::look().await.unwrap();
    app.travel(23.hours());
    releases::look().await.unwrap();
    http.assert_sent_count(1);
    app.travel(2.hours());
    releases::look().await.unwrap();
    http.assert_sent_count(2);

    let shop = kit.pos.shop.name.clone();
    http.assert_sent(move |request| {
        let sent = format!("{request:?}");
        request
            .url()
            .ends_with("/repos/joowdx/wattlark/releases/latest")
            && !sent.contains(&shop)
            && !sent.contains(SERVER)
    });
}

#[laravel::test]
async fn f031_as3_3_without_internet_nothing_is_known_and_nothing_breaks(app: Application) {
    let http = client::fake().with(LIST, client::failed_connection());
    releases::look().await.unwrap();
    releases::look().await.unwrap();
    assert_eq!(releases::newer().await.unwrap(), None);
    http.assert_sent_count(1);
    drop(http);

    app.travel(25.hours());
    let _http = client::fake().with(LIST, json!({ "message": "rate limit" }));
    releases::look().await.unwrap();
    assert_eq!(releases::newer().await.unwrap(), None);
}
