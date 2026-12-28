//! What the browser tests share: the app served on a loopback port with the 001 fakes swapped in
//! (fake LAN, manual clock), a headless Chrome, and page helpers. Without Chrome every browser
//! test prints a skip notice and passes.
#![allow(dead_code, unused_imports)]
use laravel::str::Uuid;

use crate::f001_api_common as api;
mod gesture;
mod input;
mod meters;
mod orders;
mod overlay;
mod owner_forms;
mod price_list;
mod records;
mod sales_pages;
mod setup_pages;
mod status;
mod tab;
mod tabbed_header;

use std::net::SocketAddr;
use std::path::PathBuf;
use std::time::Duration;

use app::models::User;
use app::support::fake::ManualClock;
use chromiumoxide::browser::{Browser, BrowserConfig};
use chromiumoxide::cdp::browser_protocol::target::CreateTargetParams;
use futures::StreamExt;
use laravel::Application;
use serde_json::{Value, json};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{Mutex, MutexGuard};
use tokio::task::{JoinHandle, JoinSet};

pub use api::*;
pub use gesture::SHIFT;
pub use input::{button, q};
pub use meters::*;
pub use orders::{a_sale_of, an_order_with_steps, queue};
pub use overlay::{OVERLAY, QUESTION, tile};
pub use owner_forms::*;
pub use price_list::*;
pub use records::*;
pub use sales_pages::*;
pub use setup_pages::*;
pub use status::*;
pub use tab::Tab;
pub use tabbed_header::*;

pub const WAIT: Duration = Duration::from_secs(5);
/// The test shop's gap threshold: the smallest allowed, to keep the tests short.
pub const THRESHOLD_S: u64 = 5;
pub const PHONE: (i64, i64) = (360, 800);
pub const TABLET: (i64, i64) = (768, 1024);
pub const DESKTOP: (i64, i64) = (1280, 800);
/// What `bg-primary`, the highlight, is painted in on this page.
pub const HIGHLIGHT: &str = "(() => {
    const probe = document.body.appendChild(document.createElement('i'));
    probe.className = 'bg-primary';
    const { backgroundColor } = getComputedStyle(probe);
    probe.remove();
    return backgroundColor;
})()";

/// The test app outside debug mode, where the security headers send the CSP these tests check.
pub fn create() -> Application {
    app::testing::configure()
        .with_envs([("APP_DEBUG", "false")])
        .create()
}

/// Aborts its task when dropped.
pub struct Task(JoinHandle<()>);

impl Drop for Task {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// The app on a real loopback port. The browser reaches it through a small TCP relay, so a test
/// can cut the network (`cut`) and bring it back (`resume`).
pub struct Server {
    pub url: String,
    front: SocketAddr,
    upstream: SocketAddr,
    relay: Option<Task>,
    _serving: Task,
}

pub async fn serve(app: &Application) -> Server {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("listen");
    let upstream = listener.local_addr().unwrap();
    let router = app.clone().into_router();
    let serving = tokio::spawn(async move {
        let service = router.into_make_service_with_connect_info::<SocketAddr>();
        let _ = laravel::axum::serve(listener, service).await;
    });
    let front = TcpListener::bind("127.0.0.1:0").await.expect("relay");
    let front_addr = front.local_addr().unwrap();
    Server {
        url: format!("http://{front_addr}"),
        front: front_addr,
        upstream,
        relay: Some(relay(front, upstream)),
        _serving: Task(serving),
    }
}

impl Server {
    /// Drops every open connection and refuses new ones, as if the shop's network went away.
    pub fn cut(&mut self) {
        self.relay = None;
    }

    pub async fn resume(&mut self) {
        for _ in 0..50 {
            if let Ok(front) = TcpListener::bind(self.front).await {
                self.relay = Some(relay(front, self.upstream));
                return;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        panic!("relay port {} not free again", self.front);
    }
}

fn relay(front: TcpListener, upstream: SocketAddr) -> Task {
    Task(tokio::spawn(async move {
        let mut conns = JoinSet::new();
        while let Ok((mut down, _)) = front.accept().await {
            conns.spawn(async move {
                if let Ok(mut up) = TcpStream::connect(upstream).await {
                    let _ = tokio::io::copy_bidirectional(&mut down, &mut up).await;
                }
            });
        }
    }))
}

/// Moves the manual clock along with real time, so the recorder polls as it would when served.
pub fn pump(clock: &ManualClock) -> Task {
    let clock = clock.clone();
    Task(tokio::spawn(async move {
        let mut tick = tokio::time::interval(Duration::from_millis(100));
        tick.tick().await;
        loop {
            tick.tick().await;
            clock.advance(100);
        }
    }))
}

/// Owner, shop "Main" at the test threshold, account, machine "Washer 1" and the fake meter on it.
pub async fn seed(t: &Api) -> Fixture {
    let shop = t.create_shop("Main").await;
    let body = json!({ "gap_threshold_s": THRESHOLD_S });
    t.patch(&format!("/api/shops/{shop}"), body)
        .await
        .assert_ok();
    let account = t.save_account(shop, TAPO_USERNAME, TAPO_PASSWORD).await;
    let machine = t.create_machine(shop, "Washer 1").await;
    let device = t
        .meter_in(shop, account, (METER_IP, METER_MAC), Some(machine))
        .await;
    Fixture {
        shop,
        account,
        machine,
        device,
        meter: t.lan.meter_at(METER_IP).expect("the meter"),
    }
}

/// Polls `sql` until it gives `want` (the browser's write may still be on its way), then returns
/// what it last gave.
pub async fn eventually(sql: &str, want: i64) -> i64 {
    let start = std::time::Instant::now();
    loop {
        let got = scalar(sql).await;
        if got == want || start.elapsed() > WAIT {
            return got;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

/// Routes that give a picture or data, not a page.
const NO_PAGES: [&str; 6] = [
    "/photo",
    "/code",
    "/trial",
    "/{service_photo}",
    "/small",
    "/scan",
];

/// Every signed-in page of the web routes, `{shop}`, `{machine}`, `{shift}`, `{catalogue_item}`,
/// `{payment_method}`, `{order}` and `{date}` filled in, so a new page cannot skip the checks. The
/// live stream is not a page.
pub async fn owner_pages(app: &Application, f: &Fixture) -> Vec<String> {
    let shift = a_closed_shift(f.shop).await;
    let product = a_product(f.shop).await;
    let owner = User::factory().create().await.unwrap();
    let method = a_method_with_a_sale(f.shop, &owner).await;
    let order = an_order_with_steps(f.shop, f.machine).await;
    let date = a_no_shift_day(f.shop, &owner).await;
    a_tablet_that_is_away(f.shop).await;
    let mut pages: Vec<String> = app
        .routes()
        .iter()
        .filter(|r| r.methods.iter().any(|m| m == "GET"))
        .filter(|r| r.middleware.iter().any(|m| m.ends_with("Authenticate")))
        .filter(|r| !r.uri.starts_with("/api") && r.uri != "/" && !r.uri.ends_with("/live"))
        .filter(|r| !NO_PAGES.iter().any(|picture| r.uri.ends_with(picture)))
        .map(|r| {
            r.uri
                .replace("{shop}", &f.shop.to_string())
                .replace("{machine}", &f.machine.to_string())
                .replace("{shift}", &shift.to_string())
                .replace("{catalogue_item}", &product.to_string())
                .replace("{payment_method}", &method.to_string())
                .replace("{order}", &order.to_string())
                .replace("{date}", &date)
        })
        .collect();
    for p in &pages {
        assert!(!p.contains('{'), "{p}: a page these checks cannot fill in");
    }
    pages.sort();
    pages
}

/// A shift an attendant of `shop` opened and closed, for the shift page.
async fn a_closed_shift(shop: Uuid) -> Uuid {
    use app::models::{Shift, Shop};
    let shop = Shop::find(shop).await.unwrap().expect("the shop");
    let attendant = User::factory().attendant(shop.id).create().await.unwrap();
    Shift::factory()
        .recycle(&shop)
        .recycle(&attendant)
        .closed(attendant.id)
        .create()
        .await
        .unwrap()
        .id
}

/// A payment method of `shop` that a sale of `owner` was paid by.
async fn a_method_with_a_sale(shop: Uuid, owner: &User) -> Uuid {
    use app::models::{PaymentMethodVersion, Sale, Shop};
    let shop = Shop::find(shop).await.unwrap().expect("the shop");
    let version = PaymentMethodVersion::factory()
        .recycle(&shop)
        .recycle(owner)
        .named("BPI")
        .create()
        .await
        .unwrap();
    Sale::factory()
        .recycle(&shop)
        .recycle(owner)
        .no_shift()
        .paid_by(&version, "BPI0001")
        .create()
        .await
        .unwrap();
    version.method_id
}

/// Today in `shop`, with a sale `owner` made while no shift was open.
async fn a_no_shift_day(shop: Uuid, owner: &User) -> String {
    use app::models::{Sale, Shop};
    let shop = Shop::find(shop).await.unwrap().expect("the shop");
    let sale = Sale::factory()
        .recycle(&shop)
        .recycle(owner)
        .no_shift()
        .create()
        .await
        .unwrap();
    app::support::shop_time::local_text(sale.ts_ms, &shop.time_zone).unwrap()[..10].to_owned()
}

/// A tablet of `shop` that is offline, with one record for the owner to decide and one decided, for
/// the held records and for the line about sales that may be missing.
async fn a_tablet_that_is_away(shop: Uuid) {
    use app::models::{
        HeldDecision, HeldReason, Phone, PhoneRecord, PhoneSignIn, RecordKind, Shop,
    };
    let shop = Shop::find(shop).await.unwrap().expect("the shop");
    let attendant = User::factory().attendant(shop.id).create().await.unwrap();
    let hour_ago = app::support::now_ms() - 3_600_000;
    let phone = Phone::factory()
        .recycle(&shop)
        .state(move |phone, _| {
            phone
                .name("Counter tablet".to_owned())
                .last_seen_ms(Some(hour_ago))
                .contact_due_ms(Some(hour_ago + 120_000))
        })
        .create()
        .await
        .unwrap();
    let sign_in = PhoneSignIn::factory()
        .recycle(&shop)
        .recycle(&phone)
        .recycle(&attendant)
        .create()
        .await
        .unwrap();
    let held = |seq: i64, kind: RecordKind, data: Value| {
        let sent = json!({
            "key": format!("{seq:016}"), "seq": seq,
            "kind": kind, "made_ms": hour_ago, "time_certain": false, "data": data,
        });
        PhoneRecord::factory()
            .recycle(&shop)
            .recycle(&phone)
            .recycle(&attendant)
            .recycle(&sign_in)
            .held(HeldReason::MadeAfterDisable)
            .state(move |record, _| {
                record
                    .seq(seq)
                    .kind(Some(kind))
                    .made_ms(hour_ago)
                    .time_certain(false)
                    .payload(sent.to_string())
            })
            .create()
    };
    let opening = json!({ "opening_float_minor": 50_000 });
    held(1, RecordKind::ShiftOpen, opening).await.unwrap();
    let closing = json!({ "shift": { "key": "0".repeat(16) }, "counted_minor": 50_000 });
    let closed = held(2, RecordKind::ShiftClose, closing).await.unwrap();
    HeldDecision::factory()
        .recycle(&shop)
        .recycle(&closed)
        .create()
        .await
        .unwrap();
}

async fn a_product(shop: Uuid) -> Uuid {
    use app::models::{CatalogueItem, Shop};
    let shop = Shop::find(shop).await.unwrap().expect("the shop");
    let by = User::factory().attendant(shop.id).create().await.unwrap();
    CatalogueItem::factory()
        .recycle(&shop)
        .product("sachet")
        .priced(1_500, by.id)
        .create()
        .await
        .unwrap()
        .id
}

/// Chrome or Chromium on this machine: `CHROME` if set, else the usual install places.
fn chrome_path() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("CHROME") {
        return Some(PathBuf::from(p)).filter(|p| p.exists());
    }
    [
        "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
        "/Applications/Chromium.app/Contents/MacOS/Chromium",
        "/usr/bin/google-chrome",
        "/usr/bin/chromium",
        "/usr/bin/chromium-browser",
    ]
    .iter()
    .map(PathBuf::from)
    .find(|p| p.exists())
}

// One browser test at a time per binary: parallel Chromes would blur the 2 s timings.
static ONE_AT_A_TIME: Mutex<()> = Mutex::const_new(());

pub struct Chrome {
    pub browser: Browser,
    events: Task,
    _profile: tempfile::TempDir,
    _turn: MutexGuard<'static, ()>,
}

/// A headless Chrome, or `None` (with a skip notice) when there is none.
pub async fn chrome(test: &str) -> Option<Chrome> {
    let Some(path) = chrome_path() else {
        eprintln!("SKIPPED {test}: no Chrome found (set CHROME to its path)");
        return None;
    };
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("public/build/manifest.json");
    assert!(
        manifest.exists(),
        "no built assets: run `npm run build` first"
    );
    let turn = ONE_AT_A_TIME.lock().await;
    let profile = tempfile::tempdir().expect("profile dir");
    let config = BrowserConfig::builder()
        .chrome_executable(path)
        .user_data_dir(profile.path())
        .new_headless_mode()
        .viewport(None)
        .window_size(DESKTOP.0 as u32, DESKTOP.1 as u32)
        .build()
        .expect("browser config");
    let (browser, mut handler) = Browser::launch(config).await.expect("launch Chrome");
    let events = tokio::spawn(async move { while handler.next().await.is_some() {} });
    Some(Chrome {
        browser,
        events: Task(events),
        _profile: profile,
        _turn: turn,
    })
}

impl Chrome {
    pub async fn tab(&self, server: &Server, size: (i64, i64)) -> Tab {
        self.show(CreateTargetParams::new(first_page(server)), server, size)
            .await
    }

    /// A window of its own: the tab open before stays in view and goes on drawing.
    pub async fn window(&self, server: &Server, size: (i64, i64)) -> Tab {
        let window = CreateTargetParams::builder()
            .url(first_page(server))
            .new_window(true)
            .build()
            .unwrap();
        self.show(window, server, size).await
    }

    async fn show(
        &self,
        target: CreateTargetParams,
        server: &Server,
        (width, height): (i64, i64),
    ) -> Tab {
        let page = self.browser.new_page(target).await.expect("tab");
        let tab = Tab::new(page, &server.url).await;
        tab.must("location.pathname === '/robots.txt'", "no first page")
            .await;
        tab.resize(width, height).await;
        tab
    }

    pub async fn close(mut self) {
        let _ = self.browser.close().await;
        let _ = self.browser.wait().await;
    }
}

/// A small file of the server itself: from `about:blank` the browser takes `Tab::open` for another
/// site's link and does not send the sign-in cookie.
fn first_page(server: &Server) -> String {
    format!("{}/robots.txt", server.url)
}

/// axe-core from npm, else the copy vendored for the reference browser tests.
pub fn axe_source() -> String {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    [
        "node_modules/axe-core/axe.min.js",
        "tests/fixtures/axe.min.js",
    ]
    .iter()
    .find_map(|p| std::fs::read_to_string(root.join(p)).ok())
    .expect("axe-core: neither node_modules/axe-core nor the vendored fixture is there")
}
