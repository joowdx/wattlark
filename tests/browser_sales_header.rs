//! 019 FR-033 in a real browser: the pages of Sales share one header, so their tabs never move,
//! whatever was sold and however wide the window is.

use crate::browser_common;

use browser_common::*;
use laravel::testing::prelude::*;

/// The tabs stand at the same pixel on every page of Sales, and as high in a new shop as in one that
/// sells, at three widths.
#[laravel::test(app = browser_common::create)]
async fn f019_fr033_the_tabs_of_sales_never_move(app: Application) {
    let Some(chrome) = chrome("f019_fr033_tabs").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let pages = sales_pages_of_a_selling_shop(&t).await;
    let empty = an_empty_shop(&t).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    tab.sign_in(&pages[0]).await;

    for (width, height) in [PHONE, TABLET, DESKTOP] {
        tab.resize(width, height).await;
        let in_selling = same_tabs(&tab, "Sales", &pages, &format!("selling, {width} px")).await;
        let in_empty = same_tabs(
            &tab,
            "Sales",
            &sales_pages(empty),
            &format!("empty, {width} px"),
        )
        .await;
        // A new shop has no tab for held records, so only the first tab is at the same place.
        assert_eq!(in_empty[0], in_selling[0], "at {width} px");
    }
    chrome.close().await;
}

/// On a phone each of the two lines is one line, and none is cut off.
#[laravel::test(app = browser_common::create)]
async fn f019_fr033_each_line_is_one_line_on_a_phone(app: Application) {
    let Some(chrome) = chrome("f019_fr033_lines").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let pages = sales_pages_of_a_selling_shop(&t).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in(&pages[0]).await;

    for path in pages {
        tab.open(&path).await;
        assert_eq!(
            header_lines(&tab).await,
            json!([[1, false], [1, false]]),
            "{path}"
        );
        tab.fits(&path, PHONE.0).await;
    }
    chrome.close().await;
}
