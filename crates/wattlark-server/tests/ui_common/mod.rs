//! Page-test helpers (005 T004): a browser-like client over `TestApp`'s router that keeps the
//! session cookie, sends urlencoded forms with `Sec-Fetch-Site: same-origin`, follows
//! redirects and parses pages with `scraper`.
#![allow(dead_code)]

use std::net::SocketAddr;
use std::ops::{Deref, DerefMut};

use axum::Router;
use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::{HeaderMap, Method, Request, StatusCode, header};
use http_body_util::BodyExt;
use scraper::{ElementRef, Html, Selector};
use tower::ServiceExt;

use crate::common::{OWNER_LOGIN, OWNER_PASSWORD, TestApp, local};

pub struct UiApp {
    pub t: TestApp,
    /// The browser's `wl_session` cookie.
    pub browser: Option<String>,
    pub peer: SocketAddr,
}

impl Deref for UiApp {
    type Target = TestApp;
    fn deref(&self) -> &TestApp {
        &self.t
    }
}

impl DerefMut for UiApp {
    fn deref_mut(&mut self) -> &mut TestApp {
        &mut self.t
    }
}

pub struct Page {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub text: String,
}

impl Page {
    pub fn location(&self) -> Option<&str> {
        self.headers.get(header::LOCATION)?.to_str().ok()
    }

    pub fn header(&self, name: &str) -> &str {
        self.headers
            .get(name)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
    }

    pub fn doc(&self) -> Html {
        Html::parse_document(&self.text)
    }

    /// Text of every element matching `css`, whitespace collapsed.
    pub fn texts(&self, css: &str) -> Vec<String> {
        let doc = self.doc();
        let sel = Selector::parse(css).expect("selector");
        doc.select(&sel).map(|e| squash(e)).collect()
    }

    pub fn text_of(&self, css: &str) -> Option<String> {
        self.texts(css).into_iter().next()
    }

    pub fn has(&self, css: &str) -> bool {
        let doc = self.doc();
        let sel = Selector::parse(css).expect("selector");
        doc.select(&sel).next().is_some()
    }

    /// `attr` of every element matching `css`.
    pub fn attrs(&self, css: &str, attr: &str) -> Vec<String> {
        let doc = self.doc();
        let sel = Selector::parse(css).expect("selector");
        doc.select(&sel)
            .filter_map(|e| e.value().attr(attr).map(str::to_string))
            .collect()
    }

    pub fn attr(&self, css: &str, attr: &str) -> Option<String> {
        self.attrs(css, attr).into_iter().next()
    }

    /// The page's alert (`role="alert"` inside `<main>`).
    pub fn alert(&self) -> Option<String> {
        self.text_of("main [role=alert]")
    }

    /// The error shown beside form field `name`.
    pub fn field_error(&self, name: &str) -> Option<String> {
        self.text_of(&format!("#err-{name}"))
    }

    /// Visible text of `<main>`.
    pub fn main_text(&self) -> String {
        self.text_of("main").unwrap_or_default()
    }
}

fn squash(e: ElementRef<'_>) -> String {
    e.text()
        .collect::<Vec<_>>()
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn form_encode(fields: &[(&str, &str)]) -> String {
    let enc = |s: &str| {
        s.bytes()
            .map(|b| {
                if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
                    (b as char).to_string()
                } else {
                    format!("%{b:02X}")
                }
            })
            .collect::<String>()
    };
    fields
        .iter()
        .map(|(k, v)| format!("{}={}", enc(k), enc(v)))
        .collect::<Vec<_>>()
        .join("&")
}

/// One browser request (no cookie bookkeeping); for overlapping requests in one test.
pub async fn send_raw(
    router: &Router,
    peer: SocketAddr,
    cookie: Option<&str>,
    method: Method,
    path: &str,
    form: Option<String>,
    extra: &[(&str, &str)],
) -> Page {
    let mut req = Request::builder()
        .method(method.clone())
        .uri(path)
        .header(header::HOST, "wattlark.test:8720");
    if let Some(c) = cookie {
        req = req.header(header::COOKIE, c);
    }
    let has_site = extra
        .iter()
        .any(|(k, _)| k.eq_ignore_ascii_case("sec-fetch-site"));
    let has_origin = extra.iter().any(|(k, _)| k.eq_ignore_ascii_case("origin"));
    if method == Method::POST && !has_site && !has_origin {
        req = req.header("sec-fetch-site", "same-origin");
    }
    for (k, v) in extra {
        req = req.header(*k, *v);
    }
    let body = match form {
        Some(f) => {
            req = req.header(header::CONTENT_TYPE, "application/x-www-form-urlencoded");
            Body::from(f)
        }
        None => Body::empty(),
    };
    let mut req = req.body(body).unwrap();
    req.extensions_mut().insert(ConnectInfo(peer));
    let res = router.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let headers = res.headers().clone();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    Page {
        status,
        headers,
        text: String::from_utf8_lossy(&bytes).to_string(),
    }
}

impl UiApp {
    /// No owner yet; the browser is on the server machine.
    pub async fn new() -> Self {
        Self {
            t: TestApp::new().await,
            browser: None,
            peer: local(),
        }
    }

    /// Owner set up (through the API) and the browser signed in through the sign-in page.
    pub async fn signed_in() -> Self {
        let mut u = Self {
            t: TestApp::with_owner().await,
            browser: None,
            peer: local(),
        };
        let p = u
            .post_form(
                "/login",
                &[("login", OWNER_LOGIN), ("password", OWNER_PASSWORD)],
            )
            .await;
        assert_eq!(
            p.status,
            StatusCode::SEE_OTHER,
            "sign-in failed: {}",
            p.text
        );
        assert!(u.browser.is_some());
        u
    }

    pub async fn send(
        &mut self,
        method: Method,
        path: &str,
        form: Option<String>,
        extra: &[(&str, &str)],
    ) -> Page {
        let page = send_raw(
            &self.t.router,
            self.peer,
            self.browser.as_deref(),
            method,
            path,
            form,
            extra,
        )
        .await;
        if let Some(sc) = page
            .headers
            .get(header::SET_COOKIE)
            .and_then(|v| v.to_str().ok())
        {
            let pair = sc.split(';').next().unwrap_or("").trim().to_string();
            let cleared = pair.ends_with('=') || sc.to_ascii_lowercase().contains("max-age=0");
            self.browser = if cleared { None } else { Some(pair) };
        }
        page
    }

    pub async fn get(&mut self, path: &str) -> Page {
        self.send(Method::GET, path, None, &[]).await
    }

    pub async fn post_form(&mut self, path: &str, fields: &[(&str, &str)]) -> Page {
        self.send(Method::POST, path, Some(form_encode(fields)), &[])
            .await
    }

    /// Follows `303`s (as a browser would, with `GET`) up to 10 times.
    pub async fn follow(&mut self, mut page: Page) -> Page {
        for _ in 0..10 {
            if !page.status.is_redirection() {
                return page;
            }
            let to = page
                .location()
                .expect("redirect without Location")
                .to_string();
            page = self.get(&to).await;
        }
        panic!("too many redirects");
    }

    pub async fn get_follow(&mut self, path: &str) -> Page {
        let p = self.get(path).await;
        self.follow(p).await
    }

    pub async fn post_follow(&mut self, path: &str, fields: &[(&str, &str)]) -> Page {
        let p = self.post_form(path, fields).await;
        self.follow(p).await
    }
}
