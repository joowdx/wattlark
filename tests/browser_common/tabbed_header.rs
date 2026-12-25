//! What the pages of a section with tabs share, whichever section it is.

use serde_json::{Value, json};

use super::Tab;

/// Opens `pages` and says where the tabs of `section` stand; they must stand the same on all of
/// them, under a picture and two lines.
pub async fn same_tabs(tab: &Tab, section: &str, pages: &[String], when: &str) -> Value {
    let mut first = None;
    for path in pages {
        tab.open(path).await;
        let parts = "(() => {
            const header = document.querySelector('[data-part=header]');
            return [header.childElementCount, header.querySelectorAll('h1 ~ div p').length];
        })()";
        assert_eq!(tab.js(parts).await, json!([2, 2]), "{path}, {when}");
        let here = where_the_tabs_stand(tab, section).await;
        assert_ne!(here, json!([]), "{path} has no tabs, {when}");
        let first = first.get_or_insert_with(|| here.clone());
        assert_eq!(&here, first, "the tabs moved on {path}, {when}");
    }
    first.expect("a page")
}

/// Where each tab of `section` stands on the open page: its name, then left, top, width and height.
async fn where_the_tabs_stand(tab: &Tab, section: &str) -> Value {
    tab.js(format!(
        "[...document.querySelectorAll('nav[aria-label={section}] a')].map(a => {{
            const {{ x, y, width, height }} = a.getBoundingClientRect();
            return [a.textContent, x, y + a.closest('main').scrollTop, width, height];
        }})",
    ))
    .await
}

/// Per line under the page's name: how many lines it takes, and whether it is cut off with "…".
pub async fn header_lines(tab: &Tab) -> Value {
    tab.js(
        "[...document.querySelectorAll('[data-part=header] h1 ~ div p')].map(p => {
            const style = getComputedStyle(p);
            return [Math.round(p.offsetHeight / parseFloat(style.lineHeight)),
                    p.scrollWidth > p.clientWidth && style.textOverflow === 'ellipsis'];
        })",
    )
    .await
}
