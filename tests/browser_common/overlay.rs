//! The owner's forms, which open over the page (016): opening one, the ways out of it, and
//! whether the page behind stays where it was.

use chromiumoxide::cdp::browser_protocol::emulation::{MediaFeature, SetEmulatedMediaParams};
use serde_json::Value;

use super::{Tab, button, q};

/// The open form, a pop-up or a sheet, as a CSS selector.
pub const OVERLAY: &str = ":is([data-slot=dialog-content], [data-slot=sheet-content])";
/// The question asked over the page or over a form.
pub const QUESTION: &str = "[role=alertdialog]";

/// The tile of the item called `name` in the open form.
pub fn tile(name: &str) -> String {
    format!(
        "[...document.querySelectorAll('{OVERLAY} [data-tile] > button')].find(b => b.textContent.includes({name:?}))"
    )
}

impl Tab {
    /// Presses `opener` and waits for the form called `title` to stand still.
    pub async fn open_form(&self, opener: &str, title: &str) {
        self.click(opener).await;
        self.must(
            format!(
                "document.querySelector('{OVERLAY} [data-slot$=-title]')?.textContent === {title:?}"
            ),
            &format!("no form called {title}"),
        )
        .await;
        self.still().await;
    }

    /// Moves to the tile called `name` in the open form. The tiles are one stop of the Tab key, and
    /// the arrow keys go from one to the next.
    pub async fn to_tile(&self, name: &str) {
        let on = "document.activeElement.closest('[data-tile]') !== null";
        for _ in 0..20 {
            if self.js(on).await == true {
                break;
            }
            self.tab_on().await;
        }
        let there = format!("document.activeElement === {}", tile(name));
        for _ in 0..40 {
            if self.js(&there).await == true {
                return;
            }
            self.js("window.before = document.activeElement, null")
                .await;
            self.arrow_right().await;
            self.must(
                "document.activeElement !== before",
                "the arrow key does nothing",
            )
            .await;
        }
        panic!("the arrow keys do not come to {name}");
    }

    /// Waits until nothing slides in or out.
    pub async fn still(&self) {
        self.must(
            "document.getAnimations().every(a => a.playState !== 'running' || a.effect.getTiming().iterations === Infinity
                || a.effect.target?.closest('#nprogress'))",
            "still moving",
        )
        .await;
    }

    pub async fn form_closed(&self) {
        self.must(format!("{} === null", q(OVERLAY)), "the form is still open")
            .await;
        self.must(
            "getComputedStyle(document.body).pointerEvents !== 'none'",
            "the page is still covered",
        )
        .await;
    }

    pub async fn form_is_open(&self) -> bool {
        self.js(format!("{} !== null", q(OVERLAY))).await == true
    }

    /// Presses the page beside the open form.
    pub async fn press_beside(&self) {
        self.press_at((4.0, 4.0), 1).await;
    }

    /// Whether a question is up, with this title.
    pub async fn asks(&self, title: &str) {
        self.must(
            format!("document.querySelector('{QUESTION} h2')?.textContent === {title:?}"),
            &format!("not asked {title}"),
        )
        .await;
    }

    /// Answers the question. Headless Chrome delivers no real input once one is up.
    pub async fn answer(&self, label: &str) {
        let yes = button(QUESTION, label);
        self.must(format!("{yes} != null"), "no question").await;
        self.js(format!("{yes}.click()")).await;
        self.must(
            format!("{} === null", q(QUESTION)),
            "the question is still up",
        )
        .await;
    }

    /// Where the page's parts are in the window, and how far the page is scrolled. Bring what
    /// opens the form to the centre first: pressing it does that too.
    pub async fn places(&self) -> Value {
        self.js("(main => JSON.stringify([main.scrollTop, main.clientWidth,
               ...[...main.querySelectorAll('h1, nav, button, tr, [role=listitem]')].map(e => {
                 const r = e.getBoundingClientRect();
                 return [r.x, r.y, r.width, r.height].map(Math.round);
               })]))(document.querySelector('main'))")
            .await
    }

    /// Waits until `el` is wholly in the window and, inside the form, not scrolled out of its
    /// fields.
    pub async fn in_view(&self, el: &str, what: &str) {
        self.must(
            format!(
                "(e => {{
                    const r = e.getBoundingClientRect();
                    const body = e.closest('[data-overlay-body]')?.getBoundingClientRect();
                    return r.top >= (body?.top ?? 0) - 1 && r.bottom <= (body?.bottom ?? innerHeight) + 1
                      && r.top >= -1 && r.bottom <= innerHeight + 1;
                }})({el})"
            ),
            &format!("{what} is out of view"),
        )
        .await;
    }

    pub async fn reduce_motion(&self) {
        let reduce = SetEmulatedMediaParams::builder()
            .feature(MediaFeature::new("prefers-reduced-motion", "reduce"))
            .build();
        self.page.execute(reduce).await.expect("reduced motion");
    }
}
