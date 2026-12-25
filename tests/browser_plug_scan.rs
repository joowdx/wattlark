//! 019 User Stories 2 and 3 in a real browser: the accounts, the scan and adding a plug, all on the
//! Plugs page.

mod browser_common;

use app::actions::accounts;
use app::models::AccountStatus;
use browser_common::*;
use laravel::testing::prelude::*;

/// AS2-6: the warning about a refused password leads to that account's row, in view.
#[laravel::test(app = browser_common::create)]
async fn f019_as2_6_the_warning_opens_plugs_at_the_account(app: Application) {
    let Some(chrome) = chrome("f019_as2_6").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    // No plug signs in with it, so nothing takes the refusal back.
    let refused = "refused@example.com";
    let account = t.create_account(f.shop, refused, TAPO_PASSWORD).await;
    accounts::change_status(account, AccountStatus::NeedsPassword, "auth_failed")
        .await
        .unwrap();
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in(&format!("/shops/{}/events", f.shop)).await;

    let row = format!("[id=\"account-{account}\"]");
    tab.click(&format!(
        "document.querySelector('a[href$=\"#account-{account}\"]')"
    ))
    .await;
    tab.must(
        format!(
            "location.pathname.endsWith('/plugs') && {} !== null",
            q(&row)
        ),
        "the warning does not open Plugs",
    )
    .await;
    tab.must(
        format!(
            "(() => {{ const {{ top, bottom }} = {}.getBoundingClientRect();
                return top > -1 && bottom <= innerHeight; }})()",
            q(&row)
        ),
        "the account's row is not in view",
    )
    .await;
    chrome.close().await;
}
