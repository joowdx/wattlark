//! A browser tab on the served app, with the checks the browser tests make on each page.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use chromiumoxide::Page;
use chromiumoxide::cdp::browser_protocol::emulation::SetDeviceMetricsOverrideParams;
use chromiumoxide::cdp::browser_protocol::log::{self, EventEntryAdded, LogEntrySource};
use chromiumoxide::cdp::browser_protocol::page::{
    AddScriptToEvaluateOnNewDocumentParams, CaptureScreenshotFormat,
};
use futures::StreamExt;
use serde_json::{Value, json};

use super::{OWNER_PASSWORD, OWNER_USERNAME, Task, WAIT};

/// Inertia puts a new page's own scroll position back a frame after it renders: it asks for that
/// frame, then says `navigate`.
const NOTE_SCROLL_IS_BACK: &str = "document.addEventListener('inertia:navigate',
    () => requestAnimationFrame(() => { window.scrollIsBack = true; }), { once: true });";

pub struct Tab {
    pub page: Page,
    base: String,
    /// What the browser logged for this tab: CSP violations land here.
    log: Arc<Mutex<Vec<String>>>,
    _listening: Task,
}

impl Tab {
    pub(super) async fn new(page: Page, base: &str) -> Self {
        let mut entries = page
            .event_listener::<EventEntryAdded>()
            .await
            .expect("log events");
        page.execute(log::EnableParams::default())
            .await
            .expect("log");
        page.execute(AddScriptToEvaluateOnNewDocumentParams::new(
            NOTE_SCROLL_IS_BACK,
        ))
        .await
        .expect("scroll note");
        let log = Arc::new(Mutex::new(Vec::new()));
        let sink = log.clone();
        let listening = tokio::spawn(async move {
            while let Some(e) = entries.next().await {
                let security = e.entry.source == LogEntrySource::Security;
                let text = format!(
                    "{}{}",
                    if security { "[security] " } else { "" },
                    e.entry.text
                );
                sink.lock().unwrap().push(text);
            }
        });
        Self {
            page,
            base: base.to_owned(),
            log,
            _listening: Task(listening),
        }
    }

    pub async fn resize(&self, width: i64, height: i64) {
        let mobile = width < 768;
        self.page
            .execute(SetDeviceMetricsOverrideParams::new(
                width, height, 1.0, mobile,
            ))
            .await
            .expect("viewport");
    }

    /// Runs `expr` in the page (promises are awaited) and returns its JSON value.
    pub async fn js(&self, expr: impl AsRef<str>) -> Value {
        let expr = expr.as_ref();
        self.page
            .evaluate(expr)
            .await
            .unwrap_or_else(|e| panic!("evaluate {expr}: {e}"))
            .into_value()
            .unwrap_or(Value::Null)
    }

    /// Polls `cond` every 50 ms; how long it took to hold, or `None` when `within` passed first.
    /// A page still navigating counts as not yet.
    pub async fn wait_for(&self, cond: impl AsRef<str>, within: Duration) -> Option<Duration> {
        let start = Instant::now();
        loop {
            if let Ok(r) = self.page.evaluate(cond.as_ref()).await
                && r.into_value::<Value>().ok() == Some(Value::Bool(true))
            {
                return Some(start.elapsed());
            }
            if start.elapsed() > within {
                return None;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    }

    pub async fn must(&self, cond: impl AsRef<str>, what: &str) {
        let cond = cond.as_ref();
        if self.wait_for(cond, WAIT).await.is_none() {
            let at = self
                .js("location.pathname + ': ' + document.body.innerText")
                .await;
            panic!("{what} ({cond}); at {at}");
        }
    }

    /// Opens `path` and waits for the page to render. Not with `goto`, which now and then misses that
    /// the page has loaded and then waits until it times out.
    pub async fn open(&self, path: &str) {
        let url = json!(format!("{}{path}", self.base));
        self.js(format!("window.isLeaving = true; location.href = {url}"))
            .await;
        self.must("!window.isLeaving", &format!("{path} did not open"))
            .await;
        self.rendered(path).await;
    }

    async fn rendered(&self, path: &str) {
        // A font that arrives later still moves the page, and so does Inertia.
        let ready = "document.readyState === 'complete' && document.querySelector('main') !== null
                     && document.fonts.status === 'loaded'
                     && (window.scrollIsBack || !document.querySelector('[scroll-region]'))";
        self.must(ready, &format!("{path} did not render")).await;
    }

    /// Signs in through the sign-in page, then opens `next`.
    pub async fn sign_in(&self, next: &str) {
        self.sign_in_as(OWNER_USERNAME, OWNER_PASSWORD, next).await;
    }

    /// The same as the owner of the 003 shop, who has the factory's password.
    pub async fn sign_in_as_factory_owner(&self, next: &str) {
        self.sign_in_as("owner", "password", next).await;
    }

    async fn sign_in_as(&self, username: &str, password: &str, next: &str) {
        self.open("/login").await;
        self.js(format!(
            "(() => {{ document.getElementById('login-username').value = {username:?};
              const pw = document.getElementById('login-password');
              pw.value = {password:?}; pw.form.requestSubmit(); }})()"
        ))
        .await;
        self.must("location.pathname !== '/login'", "not signed in")
            .await;
        self.open(next).await;
    }

    /// Whether the page fits the window's width with no sideways scroll.
    pub async fn fits(&self, path: &str, width: i64) {
        assert_eq!(self.js("window.innerWidth").await, width, "{path}");
        // `main` scrolls inside the frame, so it hides its own overflow from the document.
        let fits = "[document.documentElement, document.querySelector('main')].every(e => e.scrollWidth <= e.clientWidth)";
        assert_eq!(
            self.js(fits).await,
            true,
            "{path} scrolls sideways at {width} px"
        );
    }

    /// No serious or critical axe finding on the open page.
    pub async fn axe_clean(&self, path: &str, axe: &str) {
        if self.js("typeof axe").await != "object" {
            self.page.evaluate(axe).await.expect("load axe");
        }
        let r = self
            .js(
                "axe.run(document).then(r => ({ checked: r.passes.length, bad: r.violations
                   .filter(v => v.impact === 'serious' || v.impact === 'critical')
                   .map(v => v.id + ': ' + v.nodes.map(n => n.target.join(' ')).join(', ')) }))",
            )
            .await;
        assert!(
            r["checked"].as_u64().unwrap_or(0) > 0,
            "{path}: axe ran no rules: {r}"
        );
        assert_eq!(r["bad"], json!([]), "{path}: axe at {r}");
    }

    /// `el` as it looks in shades of grey.
    pub async fn grey(&self, el: &str) -> image::GrayImage {
        self.js(format!("{el}.scrollIntoView({{ block: 'center' }})"))
            .await;
        self.js(format!("{el}.id = 'seen-in-grey'")).await;
        let found = self.page.find_element("#seen-in-grey").await.unwrap();
        let png = found.screenshot(CaptureScreenshotFormat::Png).await;
        self.js("document.getElementById('seen-in-grey').removeAttribute('id')")
            .await;
        image::load_from_memory(&png.expect("a picture"))
            .expect("a PNG")
            .to_luma8()
    }

    /// Visible controls under 44 px tall, as "#id "label" NNpx". Links inside a line of text are
    /// exempt, as WCAG 2.5.8 exempts them. A tick box counts with its label, which ticks it too, and
    /// a control whose `::after` is stretched over the place it is in counts with that place.
    pub async fn small_targets(&self) -> Value {
        self.js(
            "(() => { const height = el => {
                   const over = getComputedStyle(el, '::after');
                   const stretched = over.content !== 'none' && over.position === 'absolute' && over.inset === '0px'
                       && getComputedStyle(el).position === 'static';
                   return (stretched ? el.offsetParent : el).getBoundingClientRect().height; };
               return [...document.querySelectorAll('a[href], button, input:not([type=hidden]):not([type=checkbox]):not([type=radio]), select, textarea, [data-slot=button]')]
               .filter(el => el.checkVisibility() && el.getBoundingClientRect().width > 1)
               .filter(el => !(el.tagName === 'A' && getComputedStyle(el).display === 'inline'))
               .filter(el => !(['checkbox', 'switch'].includes(el.role) && [...el.labels].some(l => l.getBoundingClientRect().height >= 44)))
               .filter(el => height(el) < 44)
               .map(el => (el.id ? '#' + el.id : el.tagName.toLowerCase()) + ' \"' + (el.textContent || el.getAttribute('aria-label') || '').trim().slice(0, 30) + '\" ' + Math.round(height(el)) + 'px'); })()",
        )
        .await
    }

    /// The URLs the page loaded from another origin.
    pub async fn foreign_loads(&self) -> Value {
        self.js(
            "[...performance.getEntriesByType('navigation'), ...performance.getEntriesByType('resource')]
               .map(e => e.name)
               .filter(u => !u.startsWith('data:') && !u.startsWith('blob:') && new URL(u).origin !== location.origin)",
        )
        .await
    }

    /// The files the page failed to load.
    pub async fn failed_loads(&self) -> Value {
        self.js(
            "[...performance.getEntriesByType('resource')].filter(e => e.responseStatus >= 400)
               .map(e => e.name + ' ' + e.responseStatus)",
        )
        .await
    }

    /// The browser's CSP violation reports for this tab so far.
    pub fn csp_violations(&self) -> Vec<String> {
        self.log
            .lock()
            .unwrap()
            .iter()
            .filter(|t| t.starts_with("[security]") || t.contains("Content Security Policy"))
            .cloned()
            .collect()
    }
}
