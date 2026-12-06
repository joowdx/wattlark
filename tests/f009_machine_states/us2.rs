//! US2: an Offline machine says since when, why, and what to do about it.
use app::models::GapCause;
use serde_json::json;

use super::*;

fn gap(f: &Fixture, cause: GapCause) -> PlugLive {
    PlugLive {
        gap_cause: Some(cause),
        last_reading: Some(f.reading(f.now - 6 * MIN)),
        ..f.live(PollState::Gap, f.now - 5 * MIN)
    }
}

#[laravel::test]
async fn f009_as2_1_an_unreachable_plug_says_since_when_and_to_scan_for_it(app: Application) {
    let f = fixture(&app).await;
    publish(&app, f.plug.id, gap(&f, GapCause::PlugUnreachable)).await;

    let s = status_of(&app, &f, "Washer 1").await;
    assert_eq!(
        s,
        json!({
            "code": "offline",
            "since_ms": f.now - 5 * MIN,
            "cause": "plug_unreachable",
            "next": {
                "text": "Check the plug has power, then scan for its address.",
                "href": format!("/shops/{}/plugs#scan", f.shop.id),
            },
        })
    );
}

#[laravel::test]
async fn f009_as2_2_a_refused_password_points_to_its_account(app: Application) {
    let f = fixture(&app).await;
    publish(&app, f.plug.id, gap(&f, GapCause::AuthFailed)).await;

    let s = status_of(&app, &f, "Washer 1").await;
    assert_eq!(s["code"], "offline");
    assert_eq!(s["cause"], "auth_failed");
    assert_eq!(
        s["next"]["href"],
        format!(
            "/shops/{}/accounts#account-{}",
            f.shop.id, f.plug.account_id
        )
    );
}

#[laravel::test]
async fn f009_as2_3_a_new_reading_leaves_offline_for_what_the_cycles_say(app: Application) {
    let f = fixture(&app).await;
    publish(&app, f.plug.id, gap(&f, GapCause::PlugUnreachable)).await;
    assert_eq!(status_of(&app, &f, "Washer 1").await["code"], "offline");

    let back = f.live(PollState::Recording, f.now);
    let feed = app.resolve::<LiveFeed>().await;
    feed.update(f.plug.id, || unreachable!("published above"), |l| *l = back);
    assert_eq!(status_of(&app, &f, "Washer 1").await["code"], "idle");

    open_cycle(&f, f.now - 20 * MIN).await;
    assert_eq!(status_of(&app, &f, "Washer 1").await["code"], "running");
}
