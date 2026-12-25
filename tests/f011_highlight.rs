//! 011 AS5-1 and AS5-3 on the server: the page carries the browser's highlight from its first byte
//! (contracts/routes.md, Highlight cookie).

use app::models::{Shop, User};
use laravel::testing::prelude::*;

/// The `<html …>` tag and the whole page at `path`, asked for with this `Cookie` header.
async fn page(
    app: &Application,
    user: Option<&User>,
    path: &str,
    cookie: Option<&str>,
) -> (String, String) {
    let mut request = app.get(path);
    if let Some(user) = user {
        request = request.acting_as(user);
    }
    if let Some(cookie) = cookie {
        request = request.header("cookie", cookie);
    }
    let html = request.await.text().to_owned();
    let start = html.find("<html").expect("an html tag");
    let end = start + html[start..].find('>').expect("its end");
    (html[start..=end].to_owned(), html)
}

async fn owner_with_a_shop() -> (User, String) {
    let user = User::factory().create().await.unwrap();
    let shop = Shop::factory().create().await.unwrap();
    (user, format!("/shops/{}/status", shop.id))
}

fn is(tag: &str, accent: &str) -> bool {
    tag.contains(&format!("data-accent=\"{accent}\""))
}

#[laravel::test]
async fn f011_as5_1_green_until_the_browser_chooses(app: Application) {
    let (owner, status) = owner_with_a_shop().await;
    for (user, path) in [(None, "/login"), (Some(&owner), status.as_str())] {
        let (tag, _) = page(&app, user, path, None).await;
        assert!(is(&tag, "green"), "{path}: {tag}");
    }
}

#[laravel::test]
async fn f011_as5_3_the_chosen_colour_from_the_first_byte(app: Application) {
    let (owner, status) = owner_with_a_shop().await;
    for accent in ["amber", "sky", "green"] {
        let cookie = format!("accent={accent}");
        for (user, path) in [
            (None, "/login"),
            (Some(&owner), status.as_str()),
            (Some(&owner), "/no-such-page"),
        ] {
            let (tag, _) = page(&app, user, path, Some(&cookie)).await;
            assert!(is(&tag, accent), "{path} with {accent}: {tag}");
        }
    }
}

#[laravel::test]
async fn f011_as5_3_an_unknown_value_is_green_and_never_printed(app: Application) {
    let (owner, status) = owner_with_a_shop().await;
    for value in [
        "zebra-stripe",
        "AMBER-LOUD",
        "\"><i-am-markup>",
        "%22%3E%3Ci-am-markup%3E",
    ] {
        let cookie = format!("accent={value}");
        for (user, path) in [(None, "/login"), (Some(&owner), status.as_str())] {
            let (tag, html) = page(&app, user, path, Some(&cookie)).await;
            assert!(is(&tag, "green"), "{path} with {value}: {tag}");
            assert!(
                !html.contains(value) && !html.contains("i-am-markup"),
                "{path} prints {value}"
            );
        }
    }
}
